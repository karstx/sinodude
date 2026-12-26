#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]

use core::{ops, panic::PanicInfo};

use atmega_hal::{
    clock::MHz16,
    delay::Delay,
    pac,
    port::{mode, Pin, Pins, PD2, PD3, PD4, PD5, PD6},
    prelude::*,
    usart::{Baudrate, Usart},
};

// ICP Pin assignments (matching reference implementation)
// TDO - D2 (input)
// TMS - D3 (output)
// TDI - D4 (output)
// TCK - D5 (output)
// Power - D6 (output)

// Firmware version
const VERSION_MAJOR: u8 = 4;
const VERSION_MINOR: u8 = 1;

// Serial protocol commands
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

// ICP command opcodes.
mod icp_cmd {
    pub const ICP_SET_IB_OFFSET_L: u8 = 0x40;
    pub const ICP_SET_IB_OFFSET_H: u8 = 0x41;
    pub const ICP_SET_IB_DATA: u8 = 0x42;
    pub const ICP_GET_IB_OFFSET: u8 = 0x43;
    pub const ICP_READ_FLASH: u8 = 0x44;
    pub const ICP_PING: u8 = 0x49;
    pub const ICP_READ_CUSTOM_BLOCK: u8 = 0x4A;
    pub const ICP_SET_XPAGE: u8 = 0x4C;
}

mod jtag_instructions {
    pub const JTAG_IDCODE: u8 = 14;
}

#[derive(PartialEq)]
enum Mode {
    Unset,
    Ready,
    Icp,
    Jtag,
}

struct IcpPins {
    tdo: Pin<mode::Input<mode::PullUp>, PD2>,
    tms: Pin<mode::Output, PD3>,
    tdi: Pin<mode::Output, PD4>,
    tck: Pin<mode::Output, PD5>,
    power: Pin<mode::Output, PD6>,
}

struct IcpController {
    pins: IcpPins,
    delay: Delay<MHz16>,
    connected: bool,
    mode: Mode,
    chip_type: Option<ChipType>,
    reset_active_high: Option<bool>,
}

/// The programming protocol a part speaks, numbered as the host sends it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ChipType {
    Type0 = 0,
    Type2 = 2,
    Type4 = 4,
    Type7 = 7,
}

impl ChipType {
    fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Type0),
            2 => Some(Self::Type2),
            4 => Some(Self::Type4),
            7 => Some(Self::Type7),
            _ => None,
        }
    }

    // These parts address more than 64 KB through a bank byte.
    fn has_bank_byte(self) -> bool {
        match self {
            Self::Type0 | Self::Type2 => false,
            Self::Type4 | Self::Type7 => true,
        }
    }
}

impl IcpController {
    fn new(pins: IcpPins) -> Self {
        Self {
            pins,
            delay: Delay::<MHz16>::new(),
            connected: false,
            mode: Mode::Unset,
            chip_type: None,
            reset_active_high: None,
        }
    }

    fn init(&mut self) {
        self.power_off();
    }

    fn power_on(&mut self) {
        self.set_tdo_pull_up(true);
        self.pins.power.set_low();
    }

    // PD7 (D7), the target's reset line: driven only in a reset-pin session, floating otherwise.
    fn drive_reset(&mut self, high: bool) {
        let port = unsafe { &*pac::PORTD::ptr() };
        port.portd().modify(|r, w| unsafe {
            w.bits(if high { r.bits() | 0x80 } else { r.bits() & !0x80 })
        });
        port.ddrd().modify(|r, w| unsafe { w.bits(r.bits() | 0x80) });
    }

    fn release_reset(&mut self) {
        let port = unsafe { &*pac::PORTD::ptr() };
        port.ddrd().modify(|r, w| unsafe { w.bits(r.bits() & !0x80) });
        port.portd().modify(|r, w| unsafe { w.bits(r.bits() & !0x80) });
    }

    fn power_off(&mut self) {
        self.release_reset();
        self.pins.power.set_high();
        // A signal left high back-powers the target through its pins, so it never sees a power-on reset.
        self.pins.tck.set_low();
        self.pins.tdi.set_low();
        self.pins.tms.set_low();
        self.mode = Mode::Unset;
        self.set_tdo_pull_up(false);
        self.connected = false;
    }

    fn delay_us(&mut self, us: u32) {
        self.delay.delay_us(us);
    }

    fn tck_high(&mut self) {
        self.pins.tck.set_high();
    }

    fn tck_low(&mut self) {
        self.pins.tck.set_low();
    }

    fn tdi_high(&mut self) {
        self.pins.tdi.set_high();
    }

    fn tdi_low(&mut self) {
        self.pins.tdi.set_low();
    }

    fn tms_high(&mut self) {
        self.pins.tms.set_high();
    }

    fn tms_low(&mut self) {
        self.pins.tms.set_low();
    }

    fn tdo_read(&self) -> bool {
        self.pins.tdo.is_high()
    }

    fn set_tdo_pull_up(&mut self, on: bool) {
        // The TDO pull-up alone keeps some targets alive while their supply is off.
        let port = unsafe { &*pac::PORTD::ptr() };
        port.portd().modify(|r, w| unsafe {
            w.bits(if on { r.bits() | 0x04 } else { r.bits() & !0x04 })
        });
    }

    fn set_chip_type(&mut self, chip_type: ChipType) {
        self.chip_type = Some(chip_type);
    }

    fn connect(&mut self) -> bool {
        // With the reset pin the target is reset, not power cycled, so it may have its own supply.
        if let Some(active_high) = self.reset_active_high {
            self.power_on();
            self.drive_reset(active_high);
            self.tck_high();
            self.tms_high();
            self.tdi_high();
            self.delay.delay_ms(100u8);
            self.drive_reset(!active_high);
            return self.enter_icp();
        }
        // Entry only works from a power cycle, and an aborted session can leave the target powered.
        self.power_off();
        self.delay.delay_ms(250u8);
        self.delay.delay_ms(50u8);
        self.power_on();
        self.enter_icp()
    }

    fn enter_icp(&mut self) -> bool {
        self.tck_high();
        self.tms_high();
        self.tdi_high();

        self.delay.delay_ms(2u8);

        self.tck_low();
        self.delay_us(1);
        self.tck_high();
        self.delay_us(32);

        // 165 TMS toggles
        for _ in 0..165 {
            self.tms_low();
            self.delay_us(2);
            self.tms_high();
            self.delay_us(2);
        }

        // 105 TDI toggles
        for _ in 0..105 {
            self.tdi_low();
            self.delay_us(2);
            self.tdi_high();
            self.delay_us(2);
        }

        // 90 TCK cycles
        for _ in 0..90 {
            self.tck_low();
            self.delay_us(2);
            self.tck_high();
            self.delay_us(2);
        }

        // 20480 TMS cycles
        for _ in 0..20480u16 {
            self.tms_low();
            self.delay_us(2);
            self.tms_high();
            self.delay_us(2);
        }

        self.delay_us(5);

        self.tms_low();
        self.shift_out_setup_first(0x96);

        for _ in 0..1636u16 {
            self.tck_low();
            self.delay_us(2);
            self.tck_high();
            self.delay_us(2);
        }

        self.delay_us(5);
        self.tms_high();
        self.delay_us(2);
        self.tms_low();
        self.delay_us(10);
        self.mode = Mode::Ready;

        // Verify connection with ping
        if self.check() {
            self.connected = true;
            true
        } else {
            self.connected = false;
            false
        }
    }

    fn reset(&mut self) {
        // only implemented for ICP
        match self.mode {
            Mode::Unset => {
                return;
            }
            Mode::Icp | Mode::Ready => {
                self.tck_high();

                self.delay_us(8);

                self.tms_high();
                self.delay_us(2);
                self.tms_low();
                self.delay_us(2);
            }
            Mode::Jtag => {
                for _ in 0..35 {
                    self.jtag_next_state(true);
                }
                self.pins.tck.set_high();
                self.pins.tms.set_low();
            }
        }

        self.mode = Mode::Ready;
    }

    fn start_mode(&mut self) {
        self.tck_low();
        self.delay_us(2);

        let mut mode: u8 = match self.mode {
            Mode::Unset => 0,
            Mode::Ready => 1,
            Mode::Icp => 150,
            Mode::Jtag => 165,
        };

        // Send MSB first
        for _ in 0..8 {
            if mode & 0x80 != 0 {
                self.tdi_high();
            } else {
                self.tdi_low();
            }

            self.tck_high();
            self.delay_us(2);
            self.tck_low();
            self.delay_us(2);

            mode <<= 1;
        }

        self.tck_high();
        self.delay_us(2);
        self.tck_low();
        self.delay_us(2);

        self.tck_high();
        self.delay_us(2);
        self.tck_low();
        self.delay_us(2);
    }

    fn shift_out_setup_first(&mut self, mut byte: u8) {
        for _ in 0..8 {
            self.tck_low();
            if byte & 0x80 != 0 {
                self.tdi_high();
            } else {
                self.tdi_low();
            }
            self.delay_us(2);
            self.tck_high();
            self.delay_us(2);
            byte <<= 1;
        }
    }

    fn disconnect(&mut self) {
        self.power_off();
    }

    fn check(&mut self) -> bool {
        self.switch_mode(Mode::Icp);

        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_L);
        self.send_icp_byte(0x69);
        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_H);
        self.send_icp_byte(0xFF);
        self.send_icp_byte(0xFF);

        self.send_icp_byte(icp_cmd::ICP_GET_IB_OFFSET);
        let response = self.receive_icp_byte();
        self.receive_icp_byte();

        response == 0x69
    }

    fn switch_mode(&mut self, mode: Mode) {
        if self.mode == mode {
            return;
        }

        if self.mode != Mode::Ready {
            self.reset();
        }

        self.mode = mode;
        self.start_mode();

        if self.mode == Mode::Icp {
            self.delay_us(800);

            self.ping_icp();
        } else if self.mode == Mode::Jtag {
            // reset JTAG state
            for _ in 0..8 {
                self.jtag_next_state(true);
            }

            self.jtag_send_instruction(2);
            self.jtag_send_data(4, 4u8);

            self.jtag_send_instruction(3);
            self.jtag_send_data(23, 0x403000u32);
            self.delay_us(50);
            self.jtag_send_data(23, 0x402000u32);
            self.jtag_send_data(23, 0x400000u32);

            self.jtag_send_instruction(2);
            self.jtag_send_data(4, 1u8);

            self.jtag_send_instruction(12);
        } else {
            panic!("Invalid mode switch");
        }
    }

    fn ping_icp(&mut self) {
        if self.mode != Mode::Icp {
            return;
        }

        self.send_icp_byte(icp_cmd::ICP_PING);
        self.send_icp_byte(0xFF);
    }

    fn send_icp_byte(&mut self, mut byte: u8) {
        // Send MSB first
        for _ in 0..8 {
            if byte & 0x80 != 0 {
                self.tdi_high();
            } else {
                self.tdi_low();
            }

            self.delay_us(2);
            self.tck_high();
            self.delay_us(2);
            self.tck_low();

            byte <<= 1;
        }

        self.delay_us(2);
        self.tck_high();
        self.delay_us(2);
        self.tck_low();

        self.tdi_low();
    }

    /// Shift 0xff out while shifting the target's status byte in, the way the dongle reads an
    /// erase result. Sampling the TDO pin once instead returns the wrong thing for most opcodes.
    fn icp_status_byte(&mut self) -> u8 {
        let mut byte: u8 = 0;
        let mut mask: u8 = 1;
        self.tdi_high();
        for _ in 0..8 {
            self.delay_us(2);
            self.tck_high();
            self.delay_us(2);
            self.tck_low();

            if self.tdo_read() {
                byte |= mask;
            }

            mask <<= 1;
        }

        self.delay_us(2);
        self.tck_high();
        self.delay_us(2);
        self.tck_low();
        self.tdi_low();

        byte
    }

    /// Drive `out` on TDI while sampling TDO on the same clocks, the way the dongle reads the
    /// echo during a page program: bytes go out MSB first, the reply assembles LSB first.
    fn exchange_icp_byte(&mut self, out: u8) -> u8 {
        let mut got: u8 = 0;
        for i in 0..8 {
            if out & (0x80 >> i) != 0 {
                self.tdi_high();
            } else {
                self.tdi_low();
            }

            self.delay_us(2);
            self.tck_high();
            self.delay_us(2);
            self.tck_low();

            if self.tdo_read() {
                got |= 1 << i;
            }
        }

        self.delay_us(2);
        self.tck_high();
        self.delay_us(2);
        self.tck_low();
        self.tdi_low();

        got
    }

    fn receive_icp_byte(&mut self) -> u8 {
        let mut byte: u8 = 0;
        let mut mask: u8 = 1;
        for _ in 0..8 {
            self.delay_us(2);
            self.tck_high();
            self.delay_us(2);
            self.tck_low();

            if self.tdo_read() {
                byte |= mask;
            }

            mask <<= 1;
        }

        self.delay_us(2);
        self.tck_high();
        self.delay_us(2);
        self.tck_low();

        byte
    }

    fn jtag_get_id(&mut self) -> u16 {
        self.switch_mode(Mode::Jtag);

        self.jtag_send_instruction(jtag_instructions::JTAG_IDCODE);
        self.jtag_receive_data(16)
    }

    fn jtag_send_instruction(&mut self, instruction: u8) {
        self.jtag_next_state(false); // Idle
        self.jtag_next_state(true); // Select-DR
        self.jtag_next_state(true); // Select-IR
        self.jtag_next_state(false); // Capture-IR
        self.jtag_next_state(false); // Shift-IR
        self.jtag_send_bits(4, instruction);
        self.jtag_next_state(true); // Update-IR
        self.jtag_next_state(false); // Idle
    }

    fn jtag_receive_data<T>(&mut self, bit_length: u8) -> T
    where
        T: Copy + From<u8> + ops::Shl<u8, Output = T> + ops::BitOrAssign<T>,
    {
        self.jtag_next_state(true); // Select-DR
        self.jtag_next_state(false); // Capture-DR
        self.jtag_next_state(false); // Shift-DR
        let data: T = self.jtag_receive_bits(bit_length);
        self.jtag_next_state(true); // Update-DR
        self.jtag_next_state(false); // Idle
        data
    }

    fn jtag_send_data<T>(&mut self, bit_length: u8, data: T)
    where
        T: Copy + From<u8> + ops::BitAnd<Output = T> + ops::Shr<u8, Output = T> + PartialEq,
    {
        self.jtag_next_state(true); // Select-DR
        self.jtag_next_state(false); // Capture-DR
        self.jtag_next_state(false); // Shift-DR
        self.jtag_send_bits(bit_length, data);
        self.jtag_next_state(true); // Update-DR
        self.jtag_next_state(false); // Idle
        self.jtag_next_state(false); // Idle? Needed, don't know why
    }

    fn jtag_next_state(&mut self, tms: bool) -> bool {
        if tms {
            self.tms_high();
        } else {
            self.tms_low();
        }

        self.pins.tck.set_high();
        self.delay_us(2);

        let b = self.pins.tdo.is_high();
        self.pins.tck.set_low();
        self.delay_us(2);

        b
    }

    fn jtag_next_state_out(&mut self, tms: bool, out: bool) -> bool {
        if out {
            self.tdi_high();
        } else {
            self.tdi_low();
        }

        self.jtag_next_state(tms)
    }

    fn jtag_send_bits<T>(&mut self, bit_length: u8, value: T)
    where
        T: Copy + From<u8> + ops::BitAnd<Output = T> + ops::Shr<u8, Output = T> + PartialEq,
    {
        for i in 0..bit_length {
            let bit = (value >> i) & T::from(1);
            let last_bit = i == (bit_length - 1);
            self.jtag_next_state_out(last_bit, bit != T::from(0));
        }

        self.pins.tdi.set_low();
    }

    fn jtag_receive_bits<T>(&mut self, bit_length: u8) -> T
    where
        T: Copy + From<u8> + ops::Shl<u8, Output = T> + ops::BitOrAssign<T>,
    {
        let mut value: T = 0.into();
        for i in 0..bit_length {
            let last_bit = i == (bit_length - 1);
            let bit = self.jtag_next_state(last_bit);
            if bit {
                value |= T::from(1) << (bit_length - 1 - i);
            }
        }

        value
    }

    fn clock(&mut self, count: u16) {
        for _ in 0..count {
            self.delay_us(2);
            self.tck_high();
            self.delay_us(2);
            self.tck_low();
        }
    }

    fn icp_set_address_type0(&mut self, addr: u32) {
        self.send_icp_byte(0x46);
        self.send_icp_byte(0xfe);
        self.send_icp_byte(0xff);
        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_L);
        self.send_icp_byte((addr & 0xFF) as u8);
        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_H);
        self.send_icp_byte(((addr & 0xFF00) >> 8) as u8);
    }

    // Chip type 0 programs one byte per command and answers each with the byte it stored.
    fn icp_write_region_type0(&mut self, addr: u32, data: &[u8], cmd: u8) -> bool {
        self.icp_set_address_type0(addr);
        for &byte in data {
            self.send_icp_byte(icp_cmd::ICP_SET_IB_DATA);
            self.send_icp_byte(byte);
            self.send_icp_byte(cmd);
            self.send_icp_byte(0x05);
            self.send_icp_byte(0x0a);
            self.send_icp_byte(0x09);
            self.send_icp_byte(0x06);
            self.clock(17);
            self.delay_us(32);
            self.clock(46);
            if !self.tdo_read() {
                return false;
            }
            if self.receive_icp_byte() != byte {
                return false;
            }
        }
        self.send_icp_byte(icp_cmd::ICP_PING);
        self.send_icp_byte(0xff);
        true
    }

    // Chip type 0 takes no erase opcode: the same command erases the whole chip or one sector.
    fn icp_erase_type0(&mut self, addr: u32) -> bool {
        self.icp_set_address_type0(addr);
        self.send_icp_byte(icp_cmd::ICP_SET_IB_DATA);
        self.send_icp_byte(0x00);
        self.send_icp_byte(((addr & 0xFF0000) >> 16) as u8);
        self.send_icp_byte(0x05);
        self.send_icp_byte(0x0a);
        self.send_icp_byte(0x09);
        self.send_icp_byte(0x06);
        self.clock(16);
        self.tck_high();
        self.delay.delay_ms(30u8);
        self.tck_low();
        self.delay.delay_ms(30u8);
        self.clock(800);
        self.delay.delay_ms(2u8);
        for _ in 0..40 {
            self.clock(1);
            if self.tdo_read() {
                self.clock(9);
                self.tck_high();
                return true;
            }
        }
        false
    }

    fn icp_select_program_space(&mut self, chip_type: ChipType) {
        let space: u8 = match chip_type {
            ChipType::Type0 => 0xfe,
            ChipType::Type2 | ChipType::Type4 | ChipType::Type7 => 0xf0,
        };
        self.send_icp_byte(0x46);
        self.send_icp_byte(space);
        self.send_icp_byte(0xff);
    }

    fn icp_erase_opcode(mode: u8, sub_flag: u8, chip_type: ChipType) -> u8 {
        match mode {
            0 => {
                if sub_flag == 0 {
                    0xe6
                } else {
                    0x55
                }
            }
            1 => {
                if chip_type == ChipType::Type7 {
                    0x4b
                } else {
                    0xaa
                }
            }
            2 => {
                if chip_type == ChipType::Type7 {
                    0x3c
                } else {
                    0xda
                }
            }
            3 => 0x5e,
            4 => 0x2d,
            _ => 0xc3,
        }
    }

    fn icp_send_key(&mut self, key: &[u8; 8], verify_addr: u32) -> u8 {
        self.switch_mode(Mode::Icp);

        self.send_icp_byte(0x4b);
        for &b in key.iter() {
            self.send_icp_byte(b);
        }

        let mut marker = [0u8; 1];
        if self.icp_read_flash(verify_addr, &mut marker, true) {
            marker[0]
        } else {
            0
        }
    }

    fn icp_read_flash(&mut self, addr: u32, buffer: &mut [u8], custom_block: bool) -> bool {
        self.switch_mode(Mode::Icp);

        let Some(chip_type) = self.chip_type else {
            return false;
        };

        self.send_icp_byte(0x46);
        self.send_icp_byte(0xFE);
        self.send_icp_byte(0xFF);

        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_L);
        self.send_icp_byte((addr & 0xFF) as u8);
        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_H);
        self.send_icp_byte(((addr & 0xFF00) >> 8) as u8);

        if chip_type.has_bank_byte() {
            self.send_icp_byte(icp_cmd::ICP_SET_XPAGE);
            self.send_icp_byte(((addr & 0xFF0000) >> 16) as u8);
        }

        let region = if custom_block {
            icp_cmd::ICP_READ_CUSTOM_BLOCK
        } else {
            icp_cmd::ICP_READ_FLASH
        };
        self.send_icp_byte(region);

        for byte in buffer.iter_mut() {
            *byte = self.receive_icp_byte();
        }

        self.reset();

        true
    }

    fn icp_write_region(&mut self, addr: u32, data: &[u8], custom_block: bool) -> bool {
        self.switch_mode(Mode::Icp);

        let Some(chip_type) = self.chip_type else {
            return false;
        };
        if data.is_empty() {
            return false;
        }
        let cmd = if custom_block { 0xa5 } else { 0x6e };
        if chip_type == ChipType::Type0 {
            return self.icp_write_region_type0(addr, data, cmd);
        }

        self.icp_select_program_space(chip_type);

        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_L);
        self.send_icp_byte((addr & 0xFF) as u8);
        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_H);
        self.send_icp_byte(((addr & 0xFF00) >> 8) as u8);
        if chip_type.has_bank_byte() {
            self.send_icp_byte(icp_cmd::ICP_SET_XPAGE);
            self.send_icp_byte(((addr & 0xFF0000) >> 16) as u8);
        }

        self.send_icp_byte(icp_cmd::ICP_SET_IB_DATA);
        self.send_icp_byte(data[0]);

        self.send_icp_byte(cmd);
        self.send_icp_byte(0x15);
        self.send_icp_byte(0x0a);
        self.send_icp_byte(0x09);
        self.send_icp_byte(0x06);

        if data.len() == 1 {
            self.send_icp_byte(0x00);
            self.send_icp_byte(0xaa);
            let echo = self.exchange_icp_byte(0x00);
            self.send_icp_byte(0x00);
            return echo == data[0];
        }

        self.send_icp_byte(data[1]);

        self.delay_us(10);

        self.send_icp_byte(0x00);
        if !self.tdo_read() {
            return false;
        }

        // The dongle validates each byte here: the reply shifted in while sending data[i] must
        // equal data[i-2]. Sampling TDO alone cannot see a wrong echo, so a corrupt program would
        // have been reported as success.
        for (i, byte) in data.iter().enumerate().skip(2) {
            let echo = self.exchange_icp_byte(*byte);
            if echo != data[i - 2] {
                return false;
            }
            self.delay_us(5);
            self.send_icp_byte(0x00);
            if !self.tdo_read() {
                return false;
            }
        }

        self.send_icp_byte(0x00);
        self.send_icp_byte(0xaa);
        // TDO must go high here to indicate success
        if !self.tdo_read() {
            return false;
        }
        self.send_icp_byte(0x00);
        self.send_icp_byte(0x00);

        self.delay_us(5);

        true
    }

    fn icp_write_flash(&mut self, addr: u32, data: &[u8]) -> bool {
        self.icp_write_region(addr, data, false)
    }

    fn icp_select_erase_space(&mut self) {
        self.send_icp_byte(0x46);
        self.send_icp_byte(0xf0);
        self.send_icp_byte(0xff);
    }

    fn icp_mass_erase(&mut self, mode: u8) -> bool {
        self.switch_mode(Mode::Icp);

        let Some(chip_type) = self.chip_type else {
            return false;
        };
        if chip_type == ChipType::Type0 {
            return self.icp_erase_type0(0);
        }

        self.icp_select_erase_space();

        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_L);
        self.send_icp_byte(0x00);
        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_H);
        self.send_icp_byte(0x00);
        if chip_type.has_bank_byte() {
            self.send_icp_byte(icp_cmd::ICP_SET_XPAGE);
            self.send_icp_byte(0x00);
        }

        self.send_icp_byte(icp_cmd::ICP_SET_IB_DATA);
        self.send_icp_byte(0x00);

        let erase_cmd = Self::icp_erase_opcode(mode, 0, chip_type);
        self.send_icp_byte(erase_cmd);
        self.send_icp_byte(0x15);
        self.send_icp_byte(0x0a);
        self.send_icp_byte(0x09);
        self.send_icp_byte(0x06);
        self.send_icp_byte(0xff);

        self.pins.tdi.set_high();

        self.delay.delay_ms(30u8);
        let mut waited_ms: u16 = 0;
        while !self.tdo_read() {
            self.delay.delay_ms(5u8);
            self.send_icp_byte(0x00);
            waited_ms += 5;
            if waited_ms >= 5000 {
                return false;
            }
        }

        true
    }

    fn icp_erase_flash(&mut self, addr: u32) -> bool {
        self.icp_erase_at(addr, 0)
    }

    fn icp_erase_eeprom_page(&mut self, addr: u32) -> bool {
        self.icp_erase_at(addr, 1)
    }

    fn icp_erase_at(&mut self, addr: u32, sub_flag: u8) -> bool {
        self.switch_mode(Mode::Icp);

        let Some(chip_type) = self.chip_type else {
            return false;
        };
        if chip_type == ChipType::Type0 {
            return self.icp_erase_type0(addr);
        }

        self.icp_select_erase_space();

        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_L);
        self.send_icp_byte((addr & 0xFF) as u8);
        self.send_icp_byte(icp_cmd::ICP_SET_IB_OFFSET_H);
        self.send_icp_byte(((addr & 0xFF00) >> 8) as u8);
        if chip_type.has_bank_byte() {
            self.send_icp_byte(icp_cmd::ICP_SET_XPAGE);
            self.send_icp_byte(((addr & 0xFF0000) >> 16) as u8);
        }

        self.send_icp_byte(icp_cmd::ICP_SET_IB_DATA);
        self.send_icp_byte(0x00);

        self.send_icp_byte(Self::icp_erase_opcode(0, sub_flag, chip_type));
        self.send_icp_byte(0x15);
        self.send_icp_byte(0x0a);
        self.send_icp_byte(0x09);
        self.send_icp_byte(0x06);
        self.send_icp_byte(0xff);

        self.delay.delay_ms(match chip_type {
            ChipType::Type2 => 150u8,
            ChipType::Type0 | ChipType::Type4 | ChipType::Type7 => 30u8,
        });

        self.icp_status_byte() == 0
    }

    fn icp_write_custom_region(&mut self, addr: u32, data: &[u8]) -> bool {
        self.icp_write_region(addr, data, true)
    }
}

#[atmega_hal::entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    #[cfg(feature = "atmega328p")]
    let pins = Pins::new(dp.PORTB, dp.PORTC, dp.PORTD);
    #[cfg(feature = "atmega328pb")]
    let pins = Pins::new(dp.PORTB, dp.PORTC, dp.PORTD, dp.PORTE);

    // Setup serial at 115200 baud
    let serial = Usart::new(
        dp.USART0,
        pins.pd0,
        pins.pd1.into_output(),
        Baudrate::<MHz16>::new(115200),
    );

    let (mut rx, mut tx) = serial.split();

    // Setup ICP pins
    let icp_pins = IcpPins {
        tdo: pins.pd2.into_pull_up_input(),
        tms: pins.pd3.into_output(),
        tdi: pins.pd4.into_output(),
        tck: pins.pd5.into_output(),
        power: pins.pd6.into_output(),
    };

    let mut icp = IcpController::new(icp_pins);

    icp.init();

    // Buffer for flash operations
    let mut buffer: [u8; 1024] = [0; 1024];

    loop {
        // Wait for command
        let Ok(cmd_byte) = nb::block!(rx.read());
        match cmd_byte {
            cmd::CMD_PING => {
                // Simple ping response
                let _ = nb::block!(tx.write(cmd::RSP_OK));
                let _ = nb::block!(tx.write(b'S'));
                let _ = nb::block!(tx.write(b'W'));
            }

            cmd::CMD_GET_VERSION => {
                // Return firmware version (major, minor)
                let _ = nb::block!(tx.write(cmd::RSP_DATA));
                let _ = nb::block!(tx.write(VERSION_MAJOR));
                let _ = nb::block!(tx.write(VERSION_MINOR));
            }

            cmd::CMD_CONNECT => {
                if icp.connect() {
                    let _ = nb::block!(tx.write(cmd::RSP_OK));
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            cmd::CMD_SET_RESET_PIN => {
                let flags = nb::block!(rx.read()).unwrap_or(0);
                icp.reset_active_high = (flags & 1 != 0).then_some(flags & 2 != 0);
                let _ = nb::block!(tx.write(cmd::RSP_OK));
            }

            cmd::CMD_DISCONNECT => {
                icp.disconnect();
                let _ = nb::block!(tx.write(cmd::RSP_OK));
            }

            cmd::CMD_GET_ID => {
                let id = icp.jtag_get_id();
                let _ = nb::block!(tx.write(cmd::RSP_DATA));
                let _ = nb::block!(tx.write((id & 0xFF) as u8));
                let _ = nb::block!(tx.write((id >> 8) as u8));
            }

            cmd::CMD_SET_CONFIG => {
                let code = nb::block!(rx.read()).unwrap_or(0xff);
                if let Some(chip_type) = ChipType::from_code(code) {
                    icp.set_chip_type(chip_type);
                    let _ = nb::block!(tx.write(cmd::RSP_OK));
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            cmd::CMD_GET_CONFIG => {
                if let Some(chip_type) = icp.chip_type {
                    let _ = nb::block!(tx.write(cmd::RSP_DATA));
                    let _ = nb::block!(tx.write(chip_type as u8));
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            cmd::CMD_READ_FLASH => {
                // Read address (4 bytes) and length (2 bytes)
                let addr = {
                    let b0 = nb::block!(rx.read()).unwrap_or(0);
                    let b1 = nb::block!(rx.read()).unwrap_or(0);
                    let b2 = nb::block!(rx.read()).unwrap_or(0);
                    let b3 = nb::block!(rx.read()).unwrap_or(0);
                    u32::from_le_bytes([b0, b1, b2, b3])
                };
                let len = {
                    let low = nb::block!(rx.read()).unwrap_or(0);
                    let high = nb::block!(rx.read()).unwrap_or(0);
                    u16::from_le_bytes([low, high]) as usize
                };

                // Clamp length to buffer size
                let read_len = len.min(buffer.len());

                if icp.icp_read_flash(addr, &mut buffer[..read_len], false) {
                    let _ = nb::block!(tx.write(cmd::RSP_DATA));
                    let _ = nb::block!(tx.write(read_len as u8));
                    let _ = nb::block!(tx.write((read_len >> 8) as u8));
                    for byte in buffer[..read_len].iter() {
                        let _ = nb::block!(tx.write(*byte));
                    }
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            cmd::CMD_READ_CUSTOM_REGION => {
                // Read address (4 bytes) and length (2 bytes)
                let addr = {
                    let b0 = nb::block!(rx.read()).unwrap_or(0);
                    let b1 = nb::block!(rx.read()).unwrap_or(0);
                    let b2 = nb::block!(rx.read()).unwrap_or(0);
                    let b3 = nb::block!(rx.read()).unwrap_or(0);
                    u32::from_le_bytes([b0, b1, b2, b3])
                };
                let len = {
                    let low = nb::block!(rx.read()).unwrap_or(0);
                    let high = nb::block!(rx.read()).unwrap_or(0);
                    u16::from_le_bytes([low, high]) as usize
                };

                // Clamp length to buffer size
                let read_len = len.min(buffer.len());

                if icp.icp_read_flash(addr, &mut buffer[..read_len], true) {
                    let _ = nb::block!(tx.write(cmd::RSP_DATA));
                    let _ = nb::block!(tx.write(read_len as u8));
                    let _ = nb::block!(tx.write((read_len >> 8) as u8));
                    for byte in buffer[..read_len].iter() {
                        let _ = nb::block!(tx.write(*byte));
                    }
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            cmd::CMD_WRITE_FLASH => {
                // Read address (4 bytes) and length (2 bytes)
                let addr = {
                    let b0 = nb::block!(rx.read()).unwrap_or(0);
                    let b1 = nb::block!(rx.read()).unwrap_or(0);
                    let b2 = nb::block!(rx.read()).unwrap_or(0);
                    let b3 = nb::block!(rx.read()).unwrap_or(0);
                    u32::from_le_bytes([b0, b1, b2, b3])
                };
                let len = {
                    let low = nb::block!(rx.read()).unwrap_or(0);
                    let high = nb::block!(rx.read()).unwrap_or(0);
                    u16::from_le_bytes([low, high]) as usize
                };

                // Clamp length to buffer size
                let write_len = len.min(buffer.len());

                // Read data to write
                for byte in buffer[..write_len].iter_mut() {
                    *byte = nb::block!(rx.read()).unwrap_or(0);
                }

                if icp.icp_write_flash(addr, &buffer[..write_len]) {
                    let _ = nb::block!(tx.write(cmd::RSP_OK));
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            cmd::CMD_SEND_KEY => {
                let mut key = [0u8; 8];
                for b in key.iter_mut() {
                    *b = nb::block!(rx.read()).unwrap_or(0);
                }
                let verify_addr = {
                    let b0 = nb::block!(rx.read()).unwrap_or(0);
                    let b1 = nb::block!(rx.read()).unwrap_or(0);
                    let b2 = nb::block!(rx.read()).unwrap_or(0);
                    let b3 = nb::block!(rx.read()).unwrap_or(0);
                    u32::from_le_bytes([b0, b1, b2, b3])
                };

                let marker = icp.icp_send_key(&key, verify_addr);
                let _ = nb::block!(tx.write(cmd::RSP_DATA));
                let _ = nb::block!(tx.write(marker));
            }

            cmd::CMD_ERASE_EEPROM_PAGE => {
                // Read address (4 bytes)
                let addr = {
                    let b0 = nb::block!(rx.read()).unwrap_or(0);
                    let b1 = nb::block!(rx.read()).unwrap_or(0);
                    let b2 = nb::block!(rx.read()).unwrap_or(0);
                    let b3 = nb::block!(rx.read()).unwrap_or(0);
                    u32::from_le_bytes([b0, b1, b2, b3])
                };

                if icp.icp_erase_eeprom_page(addr) {
                    let _ = nb::block!(tx.write(cmd::RSP_OK));
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            cmd::CMD_ERASE_FLASH_SECTOR => {
                // Read address (4 bytes)
                let addr = {
                    let b0 = nb::block!(rx.read()).unwrap_or(0);
                    let b1 = nb::block!(rx.read()).unwrap_or(0);
                    let b2 = nb::block!(rx.read()).unwrap_or(0);
                    let b3 = nb::block!(rx.read()).unwrap_or(0);
                    u32::from_le_bytes([b0, b1, b2, b3])
                };

                if icp.icp_erase_flash(addr) {
                    let _ = nb::block!(tx.write(cmd::RSP_OK));
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            cmd::CMD_MASS_ERASE => {
                let mode = nb::block!(rx.read()).unwrap_or(1);
                if icp.icp_mass_erase(mode) {
                    let _ = nb::block!(tx.write(cmd::RSP_OK));
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            cmd::CMD_WRITE_CUSTOM_REGION => {
                // Read address (4 bytes)
                let addr = {
                    let b0 = nb::block!(rx.read()).unwrap_or(0);
                    let b1 = nb::block!(rx.read()).unwrap_or(0);
                    let b2 = nb::block!(rx.read()).unwrap_or(0);
                    let b3 = nb::block!(rx.read()).unwrap_or(0);
                    u32::from_le_bytes([b0, b1, b2, b3])
                };
                // Read length (2 bytes)
                let len = {
                    let low = nb::block!(rx.read()).unwrap_or(0);
                    let high = nb::block!(rx.read()).unwrap_or(0);
                    u16::from_le_bytes([low, high]) as usize
                };

                // Clamp length to buffer size
                let write_len = len.min(buffer.len());

                // Read data to write
                for byte in buffer[..write_len].iter_mut() {
                    *byte = nb::block!(rx.read()).unwrap_or(0);
                }

                if icp.icp_write_custom_region(addr, &buffer[..write_len]) {
                    let _ = nb::block!(tx.write(cmd::RSP_OK));
                } else {
                    let _ = nb::block!(tx.write(cmd::RSP_ERR));
                }
            }

            _ => {
                // Unknown command
                let _ = nb::block!(tx.write(cmd::RSP_ERR));
            }
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    let dp = pac::Peripherals::take().unwrap();
    #[cfg(feature = "atmega328p")]
    let pins = Pins::new(dp.PORTB, dp.PORTC, dp.PORTD);
    #[cfg(feature = "atmega328pb")]
    let pins = Pins::new(dp.PORTB, dp.PORTC, dp.PORTD, dp.PORTE);

    // Setup serial at 115200 baud
    let serial = Usart::new(
        dp.USART0,
        pins.pd0,
        pins.pd1.into_output(),
        Baudrate::<MHz16>::new(115200),
    );

    let (mut _rx, mut tx) = serial.split();

    loop {
        let _ = nb::block!(tx.write(b'P'));
    }
}
