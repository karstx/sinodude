use super::super::parts::{
    find_parts_by_jtag_id, find_parts_by_part_number, format_parsed_options, hex_string,
    parse_code_options, ChipType, CustomBlock, Part, Region, SecurityLevel, SecurityRecordFormat,
    Voltage, BOOT_ROM_LOCKED, PROTECTION_FLAG_OFFSET, PROTECTION_PASSWORD_LEN,
    PROTECTION_PASSWORD_OFFSET, PROTECTION_RECORD_LEN,
};
use super::Protection;
use indicatif::{ProgressBar, ProgressStyle};
use log::debug;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use thiserror::Error;

// Expected firmware version (must match firmware)
const EXPECTED_VERSION_MAJOR: u8 = 4;

// Serial protocol commands (must match firmware)
mod cmd {
    // System commands
    pub const CMD_PING: u8 = 0x01;
    pub const CMD_GET_VERSION: u8 = 0x02;

    // Connection
    pub const CMD_CONNECT: u8 = 0x03;
    pub const CMD_DISCONNECT: u8 = 0x04;

    // Identification
    pub const CMD_GET_ID: u8 = 0x05;

    // Configuration
    pub const CMD_SET_CONFIG: u8 = 0x06;
    pub const CMD_GET_CONFIG: u8 = 0x07;

    // Memory operations
    pub const CMD_READ_FLASH: u8 = 0x08;
    pub const CMD_WRITE_FLASH: u8 = 0x09;
    pub const CMD_ERASE_FLASH_SECTOR: u8 = 0x0A;
    pub const CMD_MASS_ERASE: u8 = 0x0B;
    pub const CMD_READ_CUSTOM_REGION: u8 = 0x0C;
    pub const CMD_WRITE_CUSTOM_REGION: u8 = 0x0D;
    pub const CMD_ERASE_EEPROM_PAGE: u8 = 0x0E;
    pub const CMD_SEND_KEY: u8 = 0x0F;
    pub const CMD_SET_RESET_PIN: u8 = 0x10;

    // Response codes
    pub const RSP_OK: u8 = 0x00;
    pub const RSP_ERR: u8 = 0xFF;
    pub const RSP_DATA: u8 = 0x01;
}

fn erase_opcode_desc(mode: u8, chip_type: ChipType) -> &'static str {
    match mode {
        0 => "0xe6 sector",
        1 => {
            if chip_type == ChipType::Type7 {
                "0x4b mass"
            } else {
                "0xaa mass"
            }
        }
        2 => {
            if chip_type == ChipType::Type7 {
                "0x3c protected mass"
            } else {
                "0xda protected mass"
            }
        }
        3 => "0x5e",
        4 => "0x2d",
        _ => "0xc3 code+ISP+EEPROM",
    }
}

const CHUNK_SIZE: usize = 1024;
const EEPROM_PAGE_SIZE: usize = 256;
const BAUD_RATE: u32 = 115200;
const TIMEOUT: Duration = Duration::from_secs(5);
const KEY_ACCEPTED: u8 = 0xc0;

#[derive(Debug, Error)]
pub enum SinodudeSerialProgrammerError {
    #[error("Failed to open serial port: {0}")]
    PortOpenError(String),
    #[error("Serial I/O error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Device not responding")]
    NoResponse,
    #[error("Invalid response from device")]
    InvalidResponse,
    #[error("Connection failed")]
    ConnectionFailed,
    #[error("Operation failed")]
    OperationFailed,
    #[error("Erase failed at address {0:#x}")]
    EraseFailed(u32),
    #[error("Mass erase failed")]
    MassEraseFailed,
    #[error("Custom region write failed at address {0:#x}")]
    CustomRegionWriteFailed(u32),
    #[error("Write failed at address {0:#x}")]
    WriteFailed(u32),
    #[error("Verification failed at address {0:#x}")]
    VerificationFailed(u32),
    #[error("Firmware version mismatch: expected major version {expected}, got {actual}")]
    VersionMismatch { expected: u8, actual: u8 },
    #[error("JTAG ID mismatch: expected {expected:#06x}, got {actual:#06x}")]
    JtagIdMismatch { expected: u16, actual: u16 },
    #[error("Part number mismatch: expected {expected}, got {actual}")]
    PartNumberMismatch { expected: String, actual: String },
    #[error("Operation cancelled")]
    Cancelled,
    #[error("Customer option length {provided} exceeds maximum {max}")]
    CustomerOptionLengthExceeded { provided: usize, max: usize },
    #[error("Non-editable bits modified at byte {byte}: provided {provided:#04x}, expected {expected:#04x} (mask {mask:#04x})")]
    NonEditableBitsModified {
        byte: usize,
        provided: u8,
        expected: u8,
        mask: u8,
    },
    #[error("Writing security bits is only supported for security level 4 and chip type 7 (got {security_level:?}, {chip_type:?})")]
    UnsupportedSecurityWrite {
        security_level: SecurityLevel,
        chip_type: ChipType,
    },
    #[error("Using the reset pin needs programmer firmware 4.1 or later (this one is 4.{0})")]
    ResetPinFirmware(u8),
    #[error("Custom region verification failed at address {addr:#x}: expected {expected:02x?}, got {actual:02x?}")]
    CustomRegionVerificationFailed {
        addr: u32,
        expected: Vec<u8>,
        actual: Vec<u8>,
    },
    #[error("Unlock key rejected: the part did not accept --key")]
    UnlockKeyRejected,
    #[error("The part hides its identity: it is write-protected or password-locked. Pass its password with --key, or mass-erase it")]
    IdentityHidden,
    #[error("The mass erase did not unlock the part: it is password-protected. Pass its password with --key")]
    PasswordLocked,
    #[error("Part has no data EEPROM")]
    NoDataEeprom,
    #[error("Part {part} defines no supported protection record format")]
    UnsupportedProtection { part: String },
    #[error("Protection can only be added, not removed: byte {offset} is {current:#04x} and the requested record has {requested:#04x}; clear it with a mass erase first")]
    ProtectionNotReducible {
        offset: usize,
        current: u8,
        requested: u8,
    },
    #[error("Part does not support 5.0V required by sinodude-serial programmer. Supported voltages: {supported}")]
    UnsupportedVoltage { supported: String },
}

pub struct SinodudeSerialProgrammer {
    port: Box<dyn serialport::SerialPort>,
    chip_type: &'static Part,
    connected: bool,
    cancelled: Arc<AtomicBool>,
    /// True if code options have non-editable bits that differ from defaults (use 0xc3 erase)
    non_default_option_bits: bool,
    unlock_key: Option<[u8; 8]>,
    key_rejected: bool,
    allow_locked: bool,
    identity_hidden: bool,
    ignore_part_number: bool,
    use_reset_pin: bool,
    firmware_minor: u8,
    /// Stored custom fields read from device during init
    stored_customer_id: Option<[u8; 4]>,
    stored_operation_number: Option<[u8; 2]>,
    stored_customer_option: Option<Vec<u8>>,
    stored_security: Option<Vec<u8>>,
    stored_serial_number: Option<[u8; 4]>,
}

impl SinodudeSerialProgrammer {
    pub fn new(
        port_name: &str,
        chip_type: &'static Part,
        cancelled: Arc<AtomicBool>,
    ) -> Result<Self, SinodudeSerialProgrammerError> {
        // Check that the part supports 5.0V (required by sinodude-serial programmer)
        if !chip_type.compatible_voltages.contains(&Voltage::V5_0) {
            let supported = chip_type
                .compatible_voltages
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            return Err(SinodudeSerialProgrammerError::UnsupportedVoltage { supported });
        }

        eprintln!("Opening serial port: {}", port_name);

        let mut port = serialport::new(port_name, BAUD_RATE)
            .timeout(TIMEOUT)
            .open()
            .map_err(|e| SinodudeSerialProgrammerError::PortOpenError(e.to_string()))?;

        // Opening the port only resets the board when the port drops DTR on close; pulse it so an
        // aborted session never leaves the firmware mid-command or the target powered.
        let _ = port.write_data_terminal_ready(false);
        std::thread::sleep(Duration::from_millis(100));
        let _ = port.write_data_terminal_ready(true);
        std::thread::sleep(Duration::from_secs(2));
        let _ = port.clear(serialport::ClearBuffer::Input);

        Ok(Self {
            port,
            chip_type,
            connected: false,
            cancelled,
            non_default_option_bits: false,
            unlock_key: None,
            key_rejected: false,
            allow_locked: false,
            identity_hidden: false,
            ignore_part_number: false,
            use_reset_pin: false,
            firmware_minor: 0,
            stored_customer_id: None,
            stored_operation_number: None,
            stored_customer_option: None,
            stored_security: None,
            stored_serial_number: None,
        })
    }

    /// Provide the 8-byte password sent right after connect() to unlock a protected part.
    pub fn set_unlock_key(&mut self, key: [u8; 8]) {
        self.unlock_key = Some(key);
    }

    /// Downgrade the part-number check to a warning. Needed for a die whose identity record has
    /// been erased, which erase mode 3 (ICP 0x5E) does and no write path can undo.
    /// Reset the target through its reset pin for entry, in place of a power cycle.
    pub fn set_use_reset_pin(&mut self, on: bool) {
        self.use_reset_pin = on;
    }

    pub fn set_ignore_part_number(&mut self, ignore: bool) {
        self.ignore_part_number = ignore;
    }

    /// The serial programmer keeps no state on the programmer side, so it needs no project.
    pub fn set_project(&mut self, _project: super::Project) {}

    pub fn stored_code_options(&self) -> Option<Vec<u8>> {
        self.stored_customer_option.clone()
    }

    fn check_cancelled(&self) -> Result<(), SinodudeSerialProgrammerError> {
        if self.cancelled.load(Ordering::SeqCst) {
            Err(SinodudeSerialProgrammerError::Cancelled)
        } else {
            Ok(())
        }
    }

    fn send_command(&mut self, cmd: u8) -> Result<(), SinodudeSerialProgrammerError> {
        debug!("Sending command: {:#04x}", cmd);
        self.port.write_all(&[cmd])?;
        self.port.flush()?;
        Ok(())
    }

    fn send_bytes(&mut self, data: &[u8]) -> Result<(), SinodudeSerialProgrammerError> {
        debug!("Sending {} bytes", data.len());
        self.port.write_all(data)?;
        self.port.flush()?;
        Ok(())
    }

    fn read_byte(&mut self) -> Result<u8, SinodudeSerialProgrammerError> {
        let mut buf = [0u8; 1];
        self.port.read_exact(&mut buf)?;
        debug!("Received byte: {:#04x}", buf[0]);
        Ok(buf[0])
    }

    fn read_bytes(&mut self, len: usize) -> Result<Vec<u8>, SinodudeSerialProgrammerError> {
        let mut buf = vec![0u8; len];
        self.port.read_exact(&mut buf)?;
        debug!("Received {} bytes", len);
        Ok(buf)
    }

    fn expect_ok(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        let response = self.read_byte()?;
        if response == cmd::RSP_OK {
            Ok(())
        } else if response == cmd::RSP_ERR {
            Err(SinodudeSerialProgrammerError::OperationFailed)
        } else {
            Err(SinodudeSerialProgrammerError::InvalidResponse)
        }
    }

    pub fn ping(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        eprintln!("Pinging programmer...");
        self.send_command(cmd::CMD_PING)?;

        let response = self.read_byte()?;
        if response != cmd::RSP_OK {
            return Err(SinodudeSerialProgrammerError::NoResponse);
        }

        // Read signature bytes "SW"
        let sig = self.read_bytes(2)?;
        if sig != [b'S', b'W'] {
            return Err(SinodudeSerialProgrammerError::InvalidResponse);
        }

        eprintln!("Programmer responded successfully");
        Ok(())
    }

    pub fn get_version(&mut self) -> Result<(u8, u8), SinodudeSerialProgrammerError> {
        debug!("Getting firmware version...");
        self.send_command(cmd::CMD_GET_VERSION)?;

        let response = self.read_byte()?;
        if response != cmd::RSP_DATA {
            return Err(SinodudeSerialProgrammerError::OperationFailed);
        }

        let major = self.read_byte()?;
        let minor = self.read_byte()?;

        eprintln!("Firmware version: {}.{}", major, minor);

        Ok((major, minor))
    }

    pub fn check_version(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        let (major, minor) = self.get_version()?;
        self.firmware_minor = minor;

        if major != EXPECTED_VERSION_MAJOR {
            return Err(SinodudeSerialProgrammerError::VersionMismatch {
                expected: EXPECTED_VERSION_MAJOR,
                actual: major,
            });
        }

        Ok(())
    }

    pub fn connect(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        // The firmware keeps this setting between sessions, so it is sent off as well as on.
        if self.firmware_minor >= 1 {
            let flags = u8::from(self.use_reset_pin) | u8::from(self.chip_type.reset_pin) << 1;
            self.send_command(cmd::CMD_SET_RESET_PIN)?;
            self.send_bytes(&[flags])?;
            self.expect_ok()?;
        } else if self.use_reset_pin {
            return Err(SinodudeSerialProgrammerError::ResetPinFirmware(
                self.firmware_minor,
            ));
        }
        eprintln!("Connecting to target MCU...");
        self.send_command(cmd::CMD_CONNECT)?;
        self.expect_ok()
            .map_err(|_| SinodudeSerialProgrammerError::ConnectionFailed)?;
        self.connected = true;
        eprintln!("Connected to target MCU");
        Ok(())
    }

    pub fn disconnect(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        eprintln!("Disconnecting from target MCU...");
        self.send_command(cmd::CMD_DISCONNECT)?;
        self.expect_ok()?;
        self.connected = false;
        eprintln!("Disconnected from target MCU");
        Ok(())
    }

    pub fn get_id(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        debug!("Getting target MCU ID...");
        self.send_command(cmd::CMD_GET_ID)?;

        // Read response
        let response = self.read_byte()?;
        if response != cmd::RSP_DATA {
            return Err(SinodudeSerialProgrammerError::OperationFailed);
        }

        let mut id_bytes = [0u8; 2];
        for byte in &mut id_bytes {
            *byte = self.read_byte()?;
        }

        let id = u16::from_le_bytes(id_bytes);
        eprintln!("Target MCU ID: {:04x}", id);

        if (id == 0xffff || id == 0x0000) && id != self.chip_type.jtag_id {
            self.check_locked_identity()?;
            return Ok(());
        }

        let expected_id = self.chip_type.jtag_id;
        if id != expected_id {
            let matching_parts = find_parts_by_jtag_id(id);
            if !matching_parts.is_empty() {
                eprintln!(
                    "Parts matching JTAG ID {:#06x}: {}",
                    id,
                    matching_parts.join(", ")
                );
            }
            return Err(SinodudeSerialProgrammerError::JtagIdMismatch {
                expected: expected_id,
                actual: id,
            });
        }

        Ok(())
    }

    pub fn set_config(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        self.send_command(cmd::CMD_SET_CONFIG)?;
        self.send_bytes(&[self.chip_type.chip_type.code()])?;
        self.expect_ok()?;
        debug!(
            "Configuration set for chip type: {:?}",
            self.chip_type.chip_type
        );
        Ok(())
    }

    pub fn get_config(&mut self) -> Result<u8, SinodudeSerialProgrammerError> {
        debug!("Getting firmware config...");
        self.send_command(cmd::CMD_GET_CONFIG)?;

        let response = self.read_byte()?;
        if response != cmd::RSP_DATA {
            return Err(SinodudeSerialProgrammerError::OperationFailed);
        }

        let chip_type = self.read_byte()?;
        debug!("Firmware chip type: {:#04x}", chip_type);

        Ok(chip_type)
    }

    // A write-protected or password-locked part hides its JTAG ID or part number.
    fn check_locked_identity(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        let first = !self.identity_hidden;
        self.identity_hidden = true;
        // Write protection can keep the identity hidden even after the right key, so a mass erase goes ahead.
        if self.allow_locked {
            if first {
                eprintln!("The part hides its identity (write-protected or password-locked); trying a mass erase");
            }
            return Ok(());
        }
        if self.unlock_key.is_some() && self.key_rejected {
            return Err(SinodudeSerialProgrammerError::UnlockKeyRejected);
        }
        if !self.ignore_part_number {
            return Err(SinodudeSerialProgrammerError::IdentityHidden);
        }
        Ok(())
    }

    pub fn set_allow_locked(&mut self, allow: bool) {
        self.allow_locked = allow;
    }

    fn product_block_addr(&self) -> Result<u32, SinodudeSerialProgrammerError> {
        Ok(self.chip_type.customer_id.address + 0x200)
    }

    pub fn get_part_number(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        // These parts keep their fields in flash and carry no part number to check.
        if self.chip_type.custom_block == CustomBlock::CodeEnd {
            return Ok(());
        }
        let custom_block_addr = self.product_block_addr()?;
        self.send_command(cmd::CMD_READ_CUSTOM_REGION)?;
        self.send_bytes(&custom_block_addr.to_le_bytes())?; // Address
        self.send_bytes(&(16u16.to_le_bytes()))?; // Length
        let response = self.read_byte()?;
        if response != cmd::RSP_DATA {
            return Err(SinodudeSerialProgrammerError::OperationFailed);
        }
        let recv_len_l = self.read_byte()?; // Data length (low byte)
        let recv_len_h = self.read_byte()?; // Data length (high byte)
        let recv_len = u16::from_le_bytes([recv_len_l, recv_len_h]) as usize;
        if recv_len != 16 {
            return Err(SinodudeSerialProgrammerError::InvalidResponse);
        }

        let data = self.read_bytes(16)?;
        let mut part_number = [0u8; 5];
        part_number.copy_from_slice(&data[9..14]);

        let actual_str = hex_string(&part_number);
        eprintln!("Target Part Number: {}", actual_str);

        if part_number == [0xff; 5] {
            self.check_locked_identity()?;
            return Ok(());
        }

        let expected_part_number = self.chip_type.part_number;
        if part_number != expected_part_number {
            let expected_str = hex_string(&expected_part_number);
            let matching_parts = find_parts_by_part_number(&part_number);
            if !matching_parts.is_empty() {
                eprintln!(
                    "Parts matching part number {}: {}",
                    actual_str,
                    matching_parts.join(", ")
                );
            }
            if self.ignore_part_number {
                eprintln!(
                    "Part number mismatch ignored: expected {}, got {}",
                    expected_str, actual_str
                );
                return Ok(());
            }
            return Err(SinodudeSerialProgrammerError::PartNumberMismatch {
                expected: expected_str,
                actual: actual_str,
            });
        }

        Ok(())
    }

    fn read_region(
        &mut self,
        region: Region,
        address: u32,
        size: usize,
    ) -> Result<Vec<u8>, SinodudeSerialProgrammerError> {
        debug!(
            "Reading {} bytes from {:?} at address {:#06x}",
            size, region, address
        );
        let cmd = match region {
            Region::Custom => cmd::CMD_READ_CUSTOM_REGION,
            Region::Flash => cmd::CMD_READ_FLASH,
        };
        self.send_command(cmd)?;
        self.send_bytes(&address.to_le_bytes())?;
        self.send_bytes(&(size as u16).to_le_bytes())?;
        let response = self.read_byte()?;
        if response != cmd::RSP_DATA {
            return Err(SinodudeSerialProgrammerError::OperationFailed);
        }
        let recv_len_l = self.read_byte()?;
        let recv_len_h = self.read_byte()?;
        let recv_len = u16::from_le_bytes([recv_len_l, recv_len_h]) as usize;
        if recv_len != size {
            return Err(SinodudeSerialProgrammerError::InvalidResponse);
        }
        self.read_bytes(size)
    }

    pub fn get_code_options(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        let region = self.chip_type.options_region();

        let customer_id_addr = self.chip_type.customer_id.address;

        // Read 64 bytes from customer_id address in one transaction
        const REGION_SIZE: usize = 64;
        let buffer = self.read_region(region, customer_id_addr, REGION_SIZE)?;

        // Extract customer_id (at offset 0)
        let customer_id: [u8; 4] = buffer[0..4].try_into().unwrap();
        eprintln!("Customer ID: {}", hex_string(&customer_id));
        self.stored_customer_id = Some(customer_id);

        // Extract operation_number
        let field = &self.chip_type.operation_number;
        let offset = (field.address - customer_id_addr) as usize;
        if offset + 2 <= REGION_SIZE {
            let operation_number: [u8; 2] = buffer[offset..offset + 2].try_into().unwrap();
            eprintln!("Operation Number: {}", hex_string(&operation_number));
            self.stored_operation_number = Some(operation_number);
        }

        // Extract security bits
        let field = &self.chip_type.security;
        let offset = (field.address - customer_id_addr) as usize;
        let security_len = self.chip_type.security_length();
        if security_len > 0 && offset + security_len <= REGION_SIZE {
            let security_bits = buffer[offset..offset + security_len].to_vec();
            if self.chip_type.security_record_format == SecurityRecordFormat::Record19 {
                let (read, write, _) = self.chip_type.decode_protection_record(&security_bits);
                let groups = self.chip_type.protect_group_count();
                let r = read.iter().filter(|&&b| b).count();
                let w = write.iter().filter(|&&b| b).count();
                let flags = security_bits
                    .get(PROTECTION_FLAG_OFFSET)
                    .copied()
                    .unwrap_or(0);
                if r == 0 && w == 0 && flags == 0 {
                    eprintln!("Security: unprotected ({} groups)", groups);
                } else {
                    eprintln!(
                        "Security: {}/{} group(s) read-protected, {}/{} write-protected, flags {:02x} (sinodude security to list them)",
                        r, groups, w, groups, flags
                    );
                }
            } else {
                eprintln!(
                    "Security region ({} bytes, record format unknown): {}",
                    security_len,
                    hex_string(&security_bits)
                );
            }
            self.stored_security = Some(security_bits);
        }

        // Extract serial_number
        let field = &self.chip_type.serial_number;
        let offset = (field.address - customer_id_addr) as usize;
        if offset + 4 <= REGION_SIZE {
            let serial_number: [u8; 4] = buffer[offset..offset + 4].try_into().unwrap();
            eprintln!("Serial Number: {}", hex_string(&serial_number));
            self.stored_serial_number = Some(serial_number);
        }

        // Extract and handle code options
        let field = &self.chip_type.customer_option;
        let option_byte_count = self.chip_type.code_options.count();
        let offset = (field.address - customer_id_addr) as usize;
        let first_part_size = 4.min(option_byte_count);

        // First part from main buffer
        let mut code_options = buffer[offset..offset + first_part_size].to_vec();

        // Read upper bytes from 0x1100 in separate transaction if needed
        if option_byte_count > 4 {
            let second_part_size = option_byte_count - 4;
            let second_part = self.read_region(region, 0x1100, second_part_size)?;
            code_options.extend_from_slice(&second_part);
        }

        // Store the full customer_option (both parts)
        self.stored_customer_option = Some(code_options.clone());

        eprintln!("Code Options: {}", hex_string(&code_options));

        // Check if non-editable bits differ from defaults (only upper bytes for >4-byte options)
        if let Some(expected_upper) = self.chip_type.upper_code_option_defaults() {
            let mask = self.chip_type.code_options.mask();
            for (i, &expected) in expected_upper.iter().enumerate() {
                let idx = 4 + i;
                if idx < code_options.len() {
                    let current = code_options[idx] & !mask[idx];
                    if current != expected {
                        eprintln!(
                                "Warning: Code option byte {} has non-editable bits that differ from defaults (current: {:#04x}, expected: {:#04x})",
                                idx, current, expected
                            );
                        self.non_default_option_bits = true;
                    }
                }
            }
        }

        // Parse and display options in user-friendly format
        let options_metadata = (self.chip_type.options)();
        let parsed = parse_code_options(&code_options, &options_metadata);
        eprintln!("Code Options (parsed):\n{}", format_parsed_options(&parsed));

        Ok(())
    }

    fn send_unlock_key_if_present(
        &mut self,
        report: bool,
    ) -> Result<(), SinodudeSerialProgrammerError> {
        let Some(key) = self.unlock_key else {
            return Ok(());
        };
        let check_addr = self.product_block_addr()?;
        self.send_command(cmd::CMD_SEND_KEY)?;
        self.send_bytes(&key)?;
        self.send_bytes(&check_addr.to_le_bytes())?;

        let response = self.read_byte()?;
        if response != cmd::RSP_DATA {
            return Err(SinodudeSerialProgrammerError::InvalidResponse);
        }
        let check = self.read_byte()?;
        // An unlocked part answers 0xff to any key, so only a locked identity block confirms a rejection.
        self.key_rejected = check != KEY_ACCEPTED;
        // The check byte only reads reliably once the chip type is configured.
        if !report {
            return Ok(());
        }
        if self.key_rejected {
            eprintln!(
                "Unlock key check read {:#04x}, not {:#04x}",
                check, KEY_ACCEPTED
            );
        } else {
            eprintln!("Unlock key accepted");
        }
        Ok(())
    }

    pub fn read_init(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        self.ping()?;
        self.check_version()?;
        self.connect()?;
        self.send_unlock_key_if_present(false)?;
        self.get_id()?;
        self.set_config()?;
        self.send_unlock_key_if_present(true)?;
        self.get_part_number()?;
        self.get_code_options()?;
        Ok(())
    }

    pub fn write_init(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        self.ping()?;
        self.check_version()?;
        self.connect()?;
        self.send_unlock_key_if_present(false)?;
        self.get_id()?;
        self.set_config()?;
        self.send_unlock_key_if_present(true)?;
        self.get_part_number()?;
        self.get_code_options()?;
        Ok(())
    }

    pub fn erase_init(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        self.ping()?;
        self.check_version()?;
        self.connect()?;
        self.send_unlock_key_if_present(false)?;
        self.get_id()?;
        self.set_config()?;
        self.send_unlock_key_if_present(true)?;
        self.get_part_number()?;
        if let Err(e) = self.get_code_options() {
            debug!("erase_init: code-option read failed ({e:?}); using default erase mode");
        }
        Ok(())
    }

    pub fn read_flash(&mut self) -> Result<Vec<u8>, SinodudeSerialProgrammerError> {
        let flash_size: u32 = self.chip_type.flash_size as u32;
        let mut contents = vec![0u8; 0];

        eprintln!("Reading {} bytes from flash...", flash_size);

        let buffer_size: u16 = CHUNK_SIZE as u16;

        let progress = ProgressBar::new(flash_size as u64);
        progress.set_style(
            ProgressStyle::default_bar()
                .template("{msg} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
                .unwrap()
                .progress_chars("=>-"),
        );
        progress.set_message("Reading");

        let start = Instant::now();
        for addr in (0..flash_size).step_by(buffer_size as usize) {
            self.check_cancelled().inspect_err(|_| {
                progress.abandon_with_message("Cancelled");
            })?;
            let result = self.read_chunk(addr, buffer_size).inspect_err(|_| {
                progress.abandon_with_message("Read failed");
            })?;
            contents.extend_from_slice(&result);
            progress.set_position(addr as u64 + buffer_size as u64);
        }
        let elapsed = start.elapsed();

        progress.finish_with_message(format!("Read complete in {:.2?}", elapsed));
        Ok(contents)
    }

    pub fn read_chunk(
        &mut self,
        addr: u32,
        length: u16,
    ) -> Result<Vec<u8>, SinodudeSerialProgrammerError> {
        debug!("Reading {} bytes at {:#x}", length, addr);
        self.send_command(cmd::CMD_READ_FLASH)?;

        // Send address (4 bytes, little endian)
        let addr_bytes = addr.to_le_bytes();
        self.send_bytes(&addr_bytes)?;

        // Send length (2 bytes, little endian)
        let len_bytes = length.to_le_bytes();
        self.send_bytes(&len_bytes)?;

        // Expect data response
        let response = self.read_byte()?;
        if response != cmd::RSP_DATA {
            return Err(SinodudeSerialProgrammerError::OperationFailed);
        }

        // Read length
        let recv_len_l = self.read_byte()?; // Data length (low byte)
        let recv_len_h = self.read_byte()?; // Data length (high byte)
        let recv_len = u16::from_le_bytes([recv_len_l, recv_len_h]);
        if recv_len != length {
            return Err(SinodudeSerialProgrammerError::InvalidResponse);
        }

        // Read data
        let data = self.read_bytes(length as usize)?;
        Ok(data)
    }

    /// The data EEPROM is the first `eeprom_size` bytes of the ICP custom-block (0x4a) space, not code flash.
    pub fn read_eeprom(&mut self) -> Result<Vec<u8>, SinodudeSerialProgrammerError> {
        let size = self.chip_type.eeprom_size;
        if size == 0 {
            return Err(SinodudeSerialProgrammerError::NoDataEeprom);
        }

        eprintln!("Reading {} bytes from data EEPROM...", size);

        let progress = ProgressBar::new(size as u64);
        progress.set_style(
            ProgressStyle::default_bar()
                .template("{msg} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
                .unwrap()
                .progress_chars("=>-"),
        );
        progress.set_message("Reading");

        let mut contents = Vec::with_capacity(size);
        let start = Instant::now();
        for addr in (0..size).step_by(CHUNK_SIZE) {
            self.check_cancelled().inspect_err(|_| {
                progress.abandon_with_message("Cancelled");
            })?;
            let len = CHUNK_SIZE.min(size - addr);
            let chunk = self
                .read_region(Region::Custom, addr as u32, len)
                .inspect_err(|_| {
                    progress.abandon_with_message("Read failed");
                })?;
            contents.extend_from_slice(&chunk);
            progress.set_position(contents.len() as u64);
        }
        progress.finish_with_message(format!("Read complete in {:.2?}", start.elapsed()));

        Ok(contents)
    }

    /// Erase the whole data EEPROM, then program and verify `data` one 256-byte page at a time.
    pub fn write_eeprom(&mut self, data: &[u8]) -> Result<(), SinodudeSerialProgrammerError> {
        if self.chip_type.eeprom_size == 0 {
            return Err(SinodudeSerialProgrammerError::NoDataEeprom);
        }
        let size = self.chip_type.eeprom_size.min(data.len());

        self.erase_eeprom()?;

        eprintln!("Writing {} bytes to data EEPROM...", size);

        let progress = ProgressBar::new(size as u64);
        progress.set_style(
            ProgressStyle::default_bar()
                .template("{msg} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
                .unwrap()
                .progress_chars("=>-"),
        );
        progress.set_message("Writing");

        let start = Instant::now();
        for addr in (0..size).step_by(EEPROM_PAGE_SIZE) {
            self.check_cancelled().inspect_err(|_| {
                progress.abandon_with_message("Cancelled");
            })?;
            let end = (addr + EEPROM_PAGE_SIZE).min(size);
            self.write_custom_region(addr as u32, &data[addr..end])
                .inspect_err(|_| {
                    progress.abandon_with_message("Write failed");
                })?;
            progress.set_position(end as u64);
        }
        progress.finish_with_message(format!("Write complete in {:.2?}", start.elapsed()));

        Ok(())
    }

    fn erase_sector(&mut self, addr: u32) -> Result<(), SinodudeSerialProgrammerError> {
        debug!("Erasing sector at {:#x}", addr);
        self.send_command(cmd::CMD_ERASE_FLASH_SECTOR)?;

        // Send address (4 bytes, little endian)
        let addr_bytes = addr.to_le_bytes();
        self.send_bytes(&addr_bytes)?;

        self.expect_ok()
            .map_err(|_| SinodudeSerialProgrammerError::EraseFailed(addr))
    }

    /// Erase sectors covering the given address range
    pub fn erase_sectors(
        &mut self,
        start_addr: u32,
        end_addr: u32,
    ) -> Result<(), SinodudeSerialProgrammerError> {
        let sector_size = self.chip_type.sector_size.bytes() as u32;
        let first_sector = start_addr / sector_size;
        let last_sector = (end_addr.saturating_sub(1)) / sector_size;
        let num_sectors = last_sector - first_sector + 1;

        eprintln!(
            "Erasing {} sector(s) from {:#x} to {:#x}...",
            num_sectors,
            first_sector * sector_size,
            (last_sector + 1) * sector_size
        );

        let progress = ProgressBar::new(num_sectors as u64);
        progress.set_style(
            ProgressStyle::default_bar()
                .template("{msg} [{bar:40.cyan/blue}] {pos}/{len}")
                .unwrap()
                .progress_chars("=>-"),
        );
        progress.set_message("Erasing");

        let start = Instant::now();
        for sector in first_sector..=last_sector {
            self.check_cancelled().inspect_err(|_| {
                progress.abandon_with_message("Cancelled");
            })?;
            let sector_addr = sector * sector_size;
            self.erase_sector(sector_addr).inspect_err(|_| {
                progress.abandon_with_message("Erase failed");
            })?;
            progress.inc(1);
        }
        let elapsed = start.elapsed();
        progress.finish_with_message(format!("Erase complete in {:.2?}", elapsed));

        Ok(())
    }

    fn full_erase_modes(&self) -> Vec<u8> {
        // Mode 2 also clears the boot ROM, and mode 1 lifts protection on these parts by itself.
        if self.chip_type.boot_rom().is_some() {
            return vec![1];
        }

        let protected = self
            .stored_security
            .as_deref()
            .is_some_and(|s| s.iter().any(|&b| b != 0))
            || self.identity_hidden;

        if protected {
            vec![2, 1]
        } else if self.non_default_option_bits && self.chip_type.chip_type == ChipType::Type7 {
            vec![5, 1]
        } else {
            vec![1, 2]
        }
    }

    fn try_mass_erase(&mut self, mode: u8) -> Result<(), SinodudeSerialProgrammerError> {
        self.send_command(cmd::CMD_MASS_ERASE)?;
        self.send_bytes(&[mode])?;
        let _ = self.port.set_timeout(Duration::from_secs(30));
        let r = self
            .expect_ok()
            .map_err(|_| SinodudeSerialProgrammerError::MassEraseFailed);
        let _ = self.port.set_timeout(TIMEOUT);
        r
    }

    pub fn erase_eeprom(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        let size = self.chip_type.eeprom_size;
        if size == 0 {
            return Err(SinodudeSerialProgrammerError::NoDataEeprom);
        }
        let pages = size.div_ceil(EEPROM_PAGE_SIZE);
        eprintln!(
            "Erasing data EEPROM: {} page(s) of {} bytes...",
            pages, EEPROM_PAGE_SIZE
        );

        let progress = ProgressBar::new(pages as u64);
        progress.set_style(
            ProgressStyle::default_bar()
                .template("{msg} [{bar:40.cyan/blue}] {pos}/{len}")
                .unwrap()
                .progress_chars("=>-"),
        );
        progress.set_message("Erasing");

        let start = Instant::now();
        for page in 0..pages {
            self.check_cancelled().inspect_err(|_| {
                progress.abandon_with_message("Cancelled");
            })?;
            let addr = (page * EEPROM_PAGE_SIZE) as u32;
            self.send_command(cmd::CMD_ERASE_EEPROM_PAGE)?;
            self.send_bytes(&addr.to_le_bytes())?;
            self.expect_ok().map_err(|_| {
                progress.abandon_with_message("Erase failed");
                SinodudeSerialProgrammerError::EraseFailed(addr)
            })?;
            progress.inc(1);
        }
        progress.finish_with_message(format!("EEPROM erase complete in {:.2?}", start.elapsed()));
        Ok(())
    }

    pub fn mass_erase_with_mode(&mut self, mode: u8) -> Result<(), SinodudeSerialProgrammerError> {
        eprintln!(
            "Mass erasing flash (mode {}, {})...",
            mode,
            erase_opcode_desc(mode, self.chip_type.chip_type)
        );
        let start = Instant::now();
        self.try_mass_erase(mode)?;
        eprintln!("Mass erase complete in {:.2?}", start.elapsed());
        self.blank_security_and_set_code_option_defaults()?;
        Ok(())
    }

    pub fn mass_erase(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        let result = self.mass_erase_any_mode();
        if self.identity_hidden && result.is_err() {
            return Err(SinodudeSerialProgrammerError::PasswordLocked);
        }
        result
    }

    fn mass_erase_any_mode(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        let modes = self.full_erase_modes();
        let start = Instant::now();

        for (i, &mode) in modes.iter().enumerate() {
            eprintln!(
                "Mass erasing flash (mode {}, {})...",
                mode,
                erase_opcode_desc(mode, self.chip_type.chip_type)
            );
            match self.try_mass_erase(mode) {
                Ok(()) => {
                    eprintln!("Mass erase complete in {:.2?}", start.elapsed());
                    self.blank_security_and_set_code_option_defaults()?;
                    return Ok(());
                }
                Err(e) if i + 1 < modes.len() => {
                    eprintln!("  target refused mode {}, falling back", mode);
                    debug!("mass erase mode {} failed: {:?}", mode, e);
                }
                Err(e) => return Err(e),
            }
        }
        Err(SinodudeSerialProgrammerError::MassEraseFailed)
    }

    /// Blank security region and set high code option defaults after mass erase.
    /// For parts with >4-byte code options, writes the non-editable bits from defaults to 0x1100.
    fn blank_security_and_set_code_option_defaults(
        &mut self,
    ) -> Result<(), SinodudeSerialProgrammerError> {
        // Blank security region
        {
            let security = &self.chip_type.security;
            let security_length = self.chip_type.security_length();
            if security_length > 0 {
                eprintln!(
                    "Blanking security region at {:#x} ({} bytes)...",
                    security.address, security_length
                );
                let zeros = vec![0u8; security_length];
                self.write_fields(security.address, &zeros)?;
                self.stored_security = Some(zeros);
            }
        }

        // Set high code option defaults for parts with >4 byte options
        if let Some(upper) = self.chip_type.upper_code_option_defaults() {
            eprintln!(
                "Setting high code option defaults at {:#x} ({} bytes)...",
                0x1100,
                upper.len()
            );
            self.write_custom_region(0x1100, &upper)?;
        }

        Ok(())
    }

    pub fn read_protection(&mut self) -> Result<Protection, SinodudeSerialProgrammerError> {
        if self.chip_type.security_record_format != SecurityRecordFormat::Record19 {
            return Err(SinodudeSerialProgrammerError::UnsupportedProtection {
                part: self.part_label(),
            });
        }
        if self.chip_type.protection_exceeds_record() {
            return Err(SinodudeSerialProgrammerError::UnsupportedProtection {
                part: self.part_label(),
            });
        }
        let addr = self.chip_type.security.address;
        let raw = self.read_region(Region::Custom, addr, PROTECTION_RECORD_LEN)?;
        let (read, write, ssp_inhibit) = self.chip_type.decode_protection_record(&raw);
        Ok(Protection {
            read,
            write,
            ssp_inhibit,
            flags: raw.get(PROTECTION_FLAG_OFFSET).copied().unwrap_or(0),
            record: raw,
        })
    }

    pub fn apply_protection(
        &mut self,
        read_protect: &[bool],
        write_protect: &[bool],
        ssp_inhibit: &[bool],
        flags: u8,
        new_password: Option<&[u8; PROTECTION_PASSWORD_LEN]>,
    ) -> Result<(), SinodudeSerialProgrammerError> {
        if self.chip_type.security_record_format != SecurityRecordFormat::Record19 {
            return Err(SinodudeSerialProgrammerError::UnsupportedProtection {
                part: self.part_label(),
            });
        }
        if self.chip_type.protection_exceeds_record() {
            return Err(SinodudeSerialProgrammerError::UnsupportedProtection {
                part: self.part_label(),
            });
        }

        let existing = self
            .read_region(
                Region::Custom,
                self.chip_type.security.address,
                PROTECTION_RECORD_LEN,
            )
            .unwrap_or_else(|_| vec![0u8; PROTECTION_RECORD_LEN]);
        let mut password = [0u8; PROTECTION_PASSWORD_LEN];
        if existing.len() >= PROTECTION_PASSWORD_OFFSET + PROTECTION_PASSWORD_LEN {
            password.copy_from_slice(
                &existing[PROTECTION_PASSWORD_OFFSET
                    ..PROTECTION_PASSWORD_OFFSET + PROTECTION_PASSWORD_LEN],
            );
        }
        if let Some(p) = new_password {
            password = *p;
        }

        let record = self.chip_type.build_protection_record(
            read_protect,
            write_protect,
            ssp_inhibit,
            flags,
            &password,
        );

        for (i, (&want, &have)) in record.iter().zip(existing.iter()).enumerate() {
            if have & !want != 0 {
                return Err(SinodudeSerialProgrammerError::ProtectionNotReducible {
                    offset: i,
                    current: have,
                    requested: want,
                });
            }
        }

        eprintln!(
            "Writing protection record ({} bytes) at {:#x}...",
            PROTECTION_RECORD_LEN, self.chip_type.security.address
        );
        self.write_fields(self.chip_type.security.address, &record)
    }

    fn part_label(&self) -> String {
        hex_string(&self.chip_type.part_number)
    }

    /// Write the customer fields, which sit in code flash on some parts.
    fn write_fields(
        &mut self,
        addr: u32,
        data: &[u8],
    ) -> Result<(), SinodudeSerialProgrammerError> {
        if self.chip_type.options_region() == Region::Custom {
            return self.write_custom_region(addr, data);
        }
        self.write_chunk(addr, data)?;
        if self.read_region(Region::Flash, addr, data.len())? != data {
            return Err(SinodudeSerialProgrammerError::WriteFailed(addr));
        }
        Ok(())
    }

    pub fn write_custom_region(
        &mut self,
        addr: u32,
        data: &[u8],
    ) -> Result<(), SinodudeSerialProgrammerError> {
        debug!(
            "Writing {} bytes to custom region at {:#x}",
            data.len(),
            addr
        );
        self.send_command(cmd::CMD_WRITE_CUSTOM_REGION)?;

        // Send address (4 bytes, little endian)
        let addr_bytes = addr.to_le_bytes();
        self.send_bytes(&addr_bytes)?;

        // Send length (2 bytes, little endian)
        let len = data.len() as u16;
        let len_bytes = len.to_le_bytes();
        self.send_bytes(&len_bytes)?;

        // Send data
        self.send_bytes(data)?;

        self.expect_ok()
            .map_err(|_| SinodudeSerialProgrammerError::CustomRegionWriteFailed(addr))?;

        // Verify by reading back
        let read_back = self.read_region(Region::Custom, addr, data.len())?;
        if read_back != data {
            return Err(
                SinodudeSerialProgrammerError::CustomRegionVerificationFailed {
                    addr,
                    expected: data.to_vec(),
                    actual: read_back,
                },
            );
        }

        Ok(())
    }

    pub fn write_customer_id(
        &mut self,
        data: &[u8; 4],
    ) -> Result<(), SinodudeSerialProgrammerError> {
        let field = &self.chip_type.customer_id;
        eprintln!("Writing customer ID at {:#x}...", field.address);
        self.write_fields(field.address, data)?;
        Ok(())
    }

    pub fn write_operation_number(
        &mut self,
        data: &[u8; 2],
    ) -> Result<(), SinodudeSerialProgrammerError> {
        let field = &self.chip_type.operation_number;
        eprintln!("Writing operation number at {:#x}...", field.address);
        self.write_fields(field.address, data)?;
        Ok(())
    }

    pub fn write_customer_option(
        &mut self,
        data: &[u8],
    ) -> Result<(), SinodudeSerialProgrammerError> {
        // Validate length
        if data.len() > self.chip_type.code_options.count() {
            return Err(
                SinodudeSerialProgrammerError::CustomerOptionLengthExceeded {
                    provided: data.len(),
                    max: self.chip_type.code_options.count(),
                },
            );
        }

        // Validate that non-editable bits match default values
        let mask = self.chip_type.code_options.mask();
        let defaults = self.chip_type.code_options.defaults();
        for (i, &byte) in data.iter().enumerate() {
            if i < mask.len() && i < defaults.len() {
                // Non-editable bits are where mask is 0
                // Check that (provided & ~mask) == (default & ~mask)
                let non_editable_mask = !mask[i];
                let provided_non_editable = byte & non_editable_mask;
                let default_non_editable = defaults[i] & non_editable_mask;
                if provided_non_editable != default_non_editable {
                    return Err(SinodudeSerialProgrammerError::NonEditableBitsModified {
                        byte: i,
                        provided: byte,
                        expected: (byte & mask[i]) | default_non_editable,
                        mask: mask[i],
                    });
                }
            }
        }

        {
            let field = &self.chip_type.customer_option;
            // Split write: first 4 bytes to customer_option.address, rest to 0x1100
            // Write second region first, then the first region
            let first_part_size = 4.min(data.len());
            let second_part_size = data.len().saturating_sub(4);

            if second_part_size > 0 {
                eprintln!(
                    "Writing customer option ({} bytes) at {:#x}...",
                    second_part_size, 0x1100
                );
                self.write_custom_region(0x1100, &data[first_part_size..])?;
            }

            eprintln!(
                "Writing customer option ({} bytes) at {:#x}...",
                first_part_size, field.address
            );
            self.write_fields(field.address, &data[..first_part_size])?;
        }
        Ok(())
    }

    pub fn write_security(&mut self, data: &[u8]) -> Result<(), SinodudeSerialProgrammerError> {
        // Only security_level 4 and chip_type 0x07 are supported for writing security
        if self.chip_type.security_level != SecurityLevel::Level4
            || self.chip_type.chip_type != ChipType::Type7
        {
            return Err(SinodudeSerialProgrammerError::UnsupportedSecurityWrite {
                security_level: self.chip_type.security_level,
                chip_type: self.chip_type.chip_type,
            });
        }

        let field = &self.chip_type.security;
        eprintln!("Writing security at {:#x}...", field.address);
        self.write_fields(field.address, data)?;
        Ok(())
    }

    pub fn write_serial_number(
        &mut self,
        data: &[u8; 4],
    ) -> Result<(), SinodudeSerialProgrammerError> {
        let field = &self.chip_type.serial_number;
        eprintln!("Writing serial number at {:#x}...", field.address);
        self.write_fields(field.address, data)?;
        Ok(())
    }

    /// Write all custom fields in one transaction (from customer_id to +0x50).
    /// If `use_stored_defaults` is true, uses stored values from device as defaults
    /// for fields not provided by the user. If false, unprovided fields are left as zeros.
    pub fn write_custom_fields(
        &mut self,
        customer_id: Option<&[u8; 4]>,
        operation_number: Option<&[u8; 2]>,
        customer_option: Option<&[u8]>,
        security: Option<&[u8]>,
        serial_number: Option<&[u8; 4]>,
        use_stored_defaults: bool,
    ) -> Result<(), SinodudeSerialProgrammerError> {
        let customer_id_addr = self.chip_type.customer_id.address;

        const REGION_SIZE: usize = 64;
        let mut buffer = [0u8; REGION_SIZE];

        // Calculate offsets relative to customer_id base address
        // Use provided value or fall back to stored value from device (if use_stored_defaults)
        {
            let stored = if use_stored_defaults {
                self.stored_customer_id.as_ref()
            } else {
                None
            };
            let data = customer_id.or(stored);
            if let Some(data) = data {
                // customer_id is at offset 0
                buffer[0..4].copy_from_slice(data);
            }
        }

        {
            let stored = if use_stored_defaults {
                self.stored_operation_number.as_ref()
            } else {
                None
            };
            let data = operation_number.or(stored);
            if let Some(data) = data {
                let field = &self.chip_type.operation_number;
                let offset = (field.address - customer_id_addr) as usize;
                if offset + 2 <= REGION_SIZE {
                    buffer[offset..offset + 2].copy_from_slice(data);
                }
            }
        }

        // Track upper part of customer_option for writing to 0x1100
        let mut customer_option_upper: Option<Vec<u8>> = None;
        {
            let stored = if use_stored_defaults {
                self.stored_customer_option.as_deref()
            } else {
                None
            };
            let data = customer_option.or(stored);
            let field = &self.chip_type.customer_option;
            let offset = (field.address - customer_id_addr) as usize;

            if let Some(data) = data {
                // First 4 bytes go to the buffer at customer_option offset
                let first_part_len = data.len().min(4).min(REGION_SIZE - offset);
                if offset < REGION_SIZE {
                    buffer[offset..offset + first_part_len]
                        .copy_from_slice(&data[..first_part_len]);
                }
                // Remaining bytes (if any) go to 0x1100
                if data.len() > 4 {
                    customer_option_upper = Some(data[4..].to_vec());
                }
            }
        }

        {
            let stored = if use_stored_defaults {
                self.stored_security.as_deref()
            } else {
                None
            };
            if let Some(data) = security.or(stored) {
                let field = &self.chip_type.security;
                let offset = (field.address - customer_id_addr) as usize;
                let len = data.len().min(REGION_SIZE - offset);
                if offset < REGION_SIZE {
                    buffer[offset..offset + len].copy_from_slice(&data[..len]);
                }
            }
        }

        {
            let stored = if use_stored_defaults {
                self.stored_serial_number.as_ref()
            } else {
                None
            };
            let data = serial_number.or(stored);
            if let Some(data) = data {
                let field = &self.chip_type.serial_number;
                let offset = (field.address - customer_id_addr) as usize;
                if offset + 4 <= REGION_SIZE {
                    buffer[offset..offset + 4].copy_from_slice(data);
                }
            }
        }

        eprintln!(
            "Writing custom fields region ({} bytes) at {:#x}...",
            REGION_SIZE, customer_id_addr
        );
        self.write_fields(customer_id_addr, &buffer)?;

        // Write upper part of customer_option to 0x1100 if present
        if let Some(upper) = customer_option_upper {
            eprintln!(
                "Writing customer option upper ({} bytes) at {:#x}...",
                upper.len(),
                0x1100
            );
            self.write_custom_region(0x1100, &upper)?;
        }

        Ok(())
    }

    fn write_chunk(&mut self, addr: u32, data: &[u8]) -> Result<(), SinodudeSerialProgrammerError> {
        debug!("Writing {} bytes at {:#x}", data.len(), addr);
        self.send_command(cmd::CMD_WRITE_FLASH)?;

        // Send address (4 bytes, little endian)
        let addr_bytes = addr.to_le_bytes();
        self.send_bytes(&addr_bytes)?;

        // Send length (2 bytes, little endian)
        let len = data.len() as u16;
        let len_bytes = len.to_le_bytes();
        self.send_bytes(&len_bytes)?;

        // Send data
        self.send_bytes(data)?;

        self.expect_ok()
            .map_err(|_| SinodudeSerialProgrammerError::WriteFailed(addr))
    }

    pub fn write_flash(&mut self, firmware: &[u8]) -> Result<(), SinodudeSerialProgrammerError> {
        let flash_size = self.chip_type.code_size().min(firmware.len());

        eprintln!("Writing {} bytes to flash...", flash_size);

        let style = ProgressStyle::default_bar()
            .template("{msg} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
            .unwrap()
            .progress_chars("=>-");

        // Then write data in chunks
        let write_progress = ProgressBar::new(flash_size as u64);
        write_progress.set_style(style.clone());
        write_progress.set_message("Writing");

        let start = Instant::now();
        for addr in (0..flash_size).step_by(CHUNK_SIZE) {
            self.check_cancelled().inspect_err(|_| {
                write_progress.abandon_with_message("Cancelled");
            })?;
            let end = (addr + CHUNK_SIZE).min(flash_size);
            let chunk = &firmware[addr..end];
            self.write_chunk(addr as u32, chunk).inspect_err(|_| {
                write_progress.abandon_with_message("Write failed");
            })?;
            write_progress.set_position(end as u64);
        }
        let elapsed = start.elapsed();
        write_progress.finish_with_message(format!("Write complete in {:.2?}", elapsed));

        // Verify
        let verify_progress = ProgressBar::new(flash_size as u64);
        verify_progress.set_style(style);
        verify_progress.set_message("Verifying");

        let start = Instant::now();
        for addr in (0..flash_size).step_by(CHUNK_SIZE) {
            self.check_cancelled().inspect_err(|_| {
                verify_progress.abandon_with_message("Cancelled");
            })?;
            let end = (addr + CHUNK_SIZE).min(flash_size);
            let expected = &firmware[addr..end];
            let actual = self.read_chunk(addr as u32, (end - addr) as u16)?;

            if expected != actual.as_slice() {
                verify_progress.abandon_with_message("Verify failed");
                eprintln!("Verification failed at address {:#x}", addr);
                eprintln!("Expected: {:02x?}", expected);
                eprintln!("Actual:   {:02x?}", actual);
                return Err(SinodudeSerialProgrammerError::VerificationFailed(
                    addr as u32,
                ));
            }
            verify_progress.set_position(end as u64);
        }
        let elapsed = start.elapsed();
        verify_progress.finish_with_message(format!("Verify complete in {:.2?}", elapsed));

        Ok(())
    }

    pub fn write_boot_rom(
        &mut self,
        addr: u32,
        data: &[u8],
        lock: bool,
    ) -> Result<(), SinodudeSerialProgrammerError> {
        eprintln!(
            "Writing {} bytes to the boot ROM at {:#x}...",
            data.len(),
            addr
        );
        self.write_custom_region(self.chip_type.boot_rom_lock_addr(), &[0])?;
        for (i, chunk) in data.chunks(0x100).enumerate() {
            self.write_custom_region(addr + (i * 0x100) as u32, chunk)?;
        }
        if lock {
            eprintln!("Locking the boot ROM...");
            self.write_custom_region(self.chip_type.boot_rom_lock_addr(), &[BOOT_ROM_LOCKED])?;
        }
        Ok(())
    }

    pub fn read_boot_rom_lock(&mut self) -> Result<u8, SinodudeSerialProgrammerError> {
        let lock = self.read_region(Region::Custom, self.chip_type.boot_rom_lock_addr(), 1)?;
        Ok(lock[0])
    }

    /// Write a specific range of flash (addresses are inclusive of start, exclusive of end)
    pub fn write_flash_range(
        &mut self,
        firmware: &[u8],
        start_addr: usize,
        end_addr: usize,
    ) -> Result<(), SinodudeSerialProgrammerError> {
        let flash_size = self.chip_type.code_size().min(firmware.len());
        let start_addr = start_addr.min(flash_size);
        let end_addr = end_addr.min(flash_size);
        let range_size = end_addr.saturating_sub(start_addr);

        if range_size == 0 {
            eprintln!("Nothing to write (empty range)");
            return Ok(());
        }

        eprintln!(
            "Writing {} bytes to flash (range {:#x}-{:#x})...",
            range_size, start_addr, end_addr
        );

        let style = ProgressStyle::default_bar()
            .template("{msg} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
            .unwrap()
            .progress_chars("=>-");

        // Write data in chunks
        let write_progress = ProgressBar::new(range_size as u64);
        write_progress.set_style(style.clone());
        write_progress.set_message("Writing");

        let start = Instant::now();
        for addr in (start_addr..end_addr).step_by(CHUNK_SIZE) {
            self.check_cancelled().inspect_err(|_| {
                write_progress.abandon_with_message("Cancelled");
            })?;
            let end = (addr + CHUNK_SIZE).min(end_addr);
            let chunk = &firmware[addr..end];
            self.write_chunk(addr as u32, chunk).inspect_err(|_| {
                write_progress.abandon_with_message("Write failed");
            })?;
            write_progress.set_position((end - start_addr) as u64);
        }
        let elapsed = start.elapsed();
        write_progress.finish_with_message(format!("Write complete in {:.2?}", elapsed));

        // Verify
        let verify_progress = ProgressBar::new(range_size as u64);
        verify_progress.set_style(style);
        verify_progress.set_message("Verifying");

        let start = Instant::now();
        for addr in (start_addr..end_addr).step_by(CHUNK_SIZE) {
            self.check_cancelled().inspect_err(|_| {
                verify_progress.abandon_with_message("Cancelled");
            })?;
            let end = (addr + CHUNK_SIZE).min(end_addr);
            let expected = &firmware[addr..end];
            let actual = self.read_chunk(addr as u32, (end - addr) as u16)?;

            if expected != actual.as_slice() {
                verify_progress.abandon_with_message("Verify failed");
                eprintln!("Verification failed at address {:#x}", addr);
                eprintln!("Expected: {:02x?}", expected);
                eprintln!("Actual:   {:02x?}", actual);
                return Err(SinodudeSerialProgrammerError::VerificationFailed(
                    addr as u32,
                ));
            }
            verify_progress.set_position((end - start_addr) as u64);
        }
        let elapsed = start.elapsed();
        verify_progress.finish_with_message(format!("Verify complete in {:.2?}", elapsed));

        Ok(())
    }

    pub fn finish(&mut self) -> Result<(), SinodudeSerialProgrammerError> {
        self.disconnect()?;
        Ok(())
    }
}

impl Drop for SinodudeSerialProgrammer {
    fn drop(&mut self) {
        // Best effort cleanup, only if needed
        if self.connected {
            let _ = self.disconnect();
        }
    }
}
