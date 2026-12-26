use indexmap::IndexMap;
use phf::phf_map;

pub const PROTECTION_RECORD_LEN: usize = SecurityRecordFormat::Record19.byte_len();

pub fn hex_string(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

/// How a part stops its application from programming or erasing flash by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SspInhibit {
    None,
    /// One flag for the whole part.
    Flag,
    /// One bit per protection group.
    PerGroup,
}

pub const MAX_PROTECT_GROUPS: usize = 32;

pub const PROTECTION_BITMAP_LEN: usize = 0x10;
pub const PROTECTION_FLAG_OFFSET: usize = 0x10;
/// Makes a programmer's reads of the whole code flash return garbage.
pub const PROTECTION_FLAG_ULTRA_SECURITY: u8 = 0x03;
/// Stops the application from programming or erasing flash by itself.
pub const PROTECTION_FLAG_SSP_INHIBIT: u8 = 0x30;
/// Boot ROM lock byte value that refuses boot ROM writes.
pub const BOOT_ROM_LOCKED: u8 = 0x03;
pub const PROTECTION_PASSWORD_OFFSET: usize = 0x11;
pub const PROTECTION_PASSWORD_LEN: usize = 6;

pub mod adc2015;
pub mod ch6935a;
pub mod chks011;
pub mod chks012;
pub mod cm7916;
pub mod gs16lf601;
pub mod gs16lf602a;
pub mod gs16lf603a;
pub mod gs16lf606;
pub mod gs16lf607;
pub mod gs16lf608;
pub mod gs16lf609a;
pub mod gs16lf611;
pub mod gs16lf612;
pub mod gs16lf614;
pub mod gs16lf615;
pub mod gs16lf616;
pub mod gs16lf617;
pub mod hea08f20;
pub mod hea08f28a;
pub mod hp60207;
pub mod hp60307;
pub mod hp60405;
pub mod hp60908;
pub mod jym0532;
pub mod jym0564;
pub mod mcf8014;
pub mod md001;
pub mod mf1101h;
pub mod ps2024;
pub mod qf9408;
pub mod sh366002;
pub mod sh366006;
pub mod sh39f003;
pub mod sh39f003a;
pub mod sh39f004;
pub mod sh39f005;
pub mod sh39f323;
pub mod sh39f323a;
pub mod sh39f323c;
pub mod sh39f325;
pub mod sh39f325a;
pub mod sh39f325c;
pub mod sh39f3510;
pub mod sh39f5005;
pub mod sh39f5007;
pub mod sh68f091;
pub mod sh68f093;
pub mod sh68f093c;
pub mod sh68f097;
pub mod sh68f097b;
pub mod sh68f097w;
pub mod sh68f1000;
pub mod sh68f1001;
pub mod sh68f1002;
pub mod sh68f83;
pub mod sh68f86;
pub mod sh68f88;
pub mod sh68f881;
pub mod sh68f881w;
pub mod sh68f88h;
pub mod sh68f89;
pub mod sh68f90;
pub mod sh68f902;
pub mod sh68f902a;
pub mod sh68f903a;
pub mod sh68f90a;
pub mod sh68f91;
pub mod sh79f081;
pub mod sh79f0819;
pub mod sh79f0819a;
pub mod sh79f081a;
pub mod sh79f081b;
pub mod sh79f082;
pub mod sh79f083;
pub mod sh79f083a;
pub mod sh79f083b;
pub mod sh79f084a;
pub mod sh79f084b;
pub mod sh79f085;
pub mod sh79f086;
pub mod sh79f088;
pub mod sh79f088b;
pub mod sh79f089;
pub mod sh79f161;
pub mod sh79f1611;
pub mod sh79f1612;
pub mod sh79f1612a;
pub mod sh79f1612b;
pub mod sh79f1614;
pub mod sh79f1615;
pub mod sh79f1616;
pub mod sh79f1616b;
pub mod sh79f1617;
pub mod sh79f1617a;
pub mod sh79f1618;
pub mod sh79f1618a;
pub mod sh79f1619;
pub mod sh79f1619a;
pub mod sh79f1619b;
pub mod sh79f161a;
pub mod sh79f161b;
pub mod sh79f162;
pub mod sh79f1620;
pub mod sh79f1620b;
pub mod sh79f1621;
pub mod sh79f1621a;
pub mod sh79f1622;
pub mod sh79f1623;
pub mod sh79f1624a;
pub mod sh79f1624b;
pub mod sh79f1625;
pub mod sh79f1627;
pub mod sh79f1627a;
pub mod sh79f1628;
pub mod sh79f163;
pub mod sh79f1630;
pub mod sh79f1631;
pub mod sh79f1633;
pub mod sh79f164;
pub mod sh79f1640;
pub mod sh79f165;
pub mod sh79f166;
pub mod sh79f166a;
pub mod sh79f166b;
pub mod sh79f166c;
pub mod sh79f168;
pub mod sh79f169;
pub mod sh79f169b;
pub mod sh79f2201;
pub mod sh79f2202;
pub mod sh79f2202a;
pub mod sh79f2203;
pub mod sh79f2203a;
pub mod sh79f2204;
pub mod sh79f2206;
pub mod sh79f2206a;
pub mod sh79f2211;
pub mod sh79f2221;
pub mod sh79f2401;
pub mod sh79f2601;
pub mod sh79f2603;
pub mod sh79f2611;
pub mod sh79f32;
pub mod sh79f321;
pub mod sh79f3212;
pub mod sh79f3212w;
pub mod sh79f3213;
pub mod sh79f3213a;
pub mod sh79f3214;
pub mod sh79f3215;
pub mod sh79f3218;
pub mod sh79f3221;
pub mod sh79f3252;
pub mod sh79f326;
pub mod sh79f326a;
pub mod sh79f328;
pub mod sh79f3281;
pub mod sh79f3281a;
pub mod sh79f3283;
pub mod sh79f3283a;
pub mod sh79f3284;
pub mod sh79f3285;
pub mod sh79f328a;
pub mod sh79f329;
pub mod sh79f329a;
pub mod sh79f64;
pub mod sh79f6412;
pub mod sh79f6413;
pub mod sh79f642;
pub mod sh79f6421;
pub mod sh79f6428;
pub mod sh79f6428a;
pub mod sh79f642b;
pub mod sh79f6431;
pub mod sh79f6432;
pub mod sh79f6433;
pub mod sh79f6436;
pub mod sh79f6441;
pub mod sh79f6442;
pub mod sh79f6461;
pub mod sh79f6470;
pub mod sh79f6481;
pub mod sh79f6481a;
pub mod sh79f6482;
pub mod sh79f6483;
pub mod sh79f6484;
pub mod sh79f6485;
pub mod sh79f6486;
pub mod sh79f6488;
pub mod sh79f6489;
pub mod sh79f6489h;
pub mod sh79f649;
pub mod sh79f7010;
pub mod sh79f7011a;
pub mod sh79f7012;
pub mod sh79f7013a;
pub mod sh79f7015;
pub mod sh79f7016;
pub mod sh79f7017;
pub mod sh79f7019a;
pub mod sh79f7019f;
pub mod sh79f7021a;
pub mod sh79f7022;
pub mod sh79f7099;
pub mod sh79f7416;
pub mod sh79f9010;
pub mod sh79f9202;
pub mod sh79f9203;
pub mod sh79f9204;
pub mod sh79f9206;
pub mod sh79f9209;
pub mod sh79f9211;
pub mod sh79f9212;
pub mod sh79f9219;
pub mod sh79f9230;
pub mod sh79f9258;
pub mod sh79f9259;
pub mod sh79f9260;
pub mod sh79f9260a;
pub mod sh79f9261;
pub mod sh79f9262;
pub mod sh79f9263;
pub mod sh79f9263a;
pub mod sh79f9267;
pub mod sh79f9269;
pub mod sh79f9270;
pub mod sh79f9271;
pub mod sh79f9272;
pub mod sh79f9273;
pub mod sh79f9401;
pub mod sh79f9402;
pub mod sh79f9403;
pub mod sh79f9404;
pub mod sh79f9405;
pub mod sh79f9406;
pub mod sh79f9407;
pub mod sh79f9408;
pub mod sh79f9409;
pub mod sh79f9410;
pub mod sh79f9412;
pub mod sh79f9415;
pub mod sh79f9420;
pub mod sh79f9421;
pub mod sh79f9460;
pub mod sh79f9461;
pub mod sh79f9461a;
pub mod sh79f9462;
pub mod sh79f9462a;
pub mod sh79f9463;
pub mod sh79f9463a;
pub mod sh79f9468;
pub mod sh79f9476;
pub mod sh79f9601;
pub mod sh79f9602;
pub mod sh79f9603;
pub mod sh79f9604;
pub mod sh79f9608;
pub mod sh79f9611;
pub mod sh79f9612;
pub mod sh79f9660;
pub mod sh79f9661;
pub mod sh79f9661a;
pub mod sh79f9662;
pub mod sh79f9670;
pub mod sh79f9801;
pub mod sh79m081a;
pub mod sh79m083a;
pub mod sh79m083b;
pub mod sh79m084b;
pub mod sh79m1612b;
pub mod sh79m1634;
pub mod sh79m9266;
pub mod sh79m9280;
pub mod sh79m9413;
pub mod sh79m9464;
pub mod sh79m9606;
pub mod sh79m9607;
pub mod sh79m9607a;
pub mod sh79m9613;
pub mod sh86295;
pub mod sh86313;
pub mod sh86315;
pub mod sh86331;
pub mod sh86f6601;
pub mod sh86f7061;
pub mod sh86f7066;
pub mod sh86f7066w;
pub mod sh86f7086;
pub mod sh86f7088;
pub mod sh87f8941;
pub mod sh88f2049;
pub mod sh88f2051;
pub mod sh88f2051a;
pub mod sh88f2051b;
pub mod sh88f4051;
pub mod sh88f4051a;
pub mod sh88f4051b;
pub mod sh88f48;
pub mod sh88f516;
pub mod sh88f54;
pub mod sh88f6161;
pub mod sh88f6162;
pub mod sh88f6163;
pub mod sh89f52;
pub mod sh99f01;
pub mod sh99f201;
pub mod sh99f201b;
pub mod sh99f221;
pub mod xa2000;
pub mod zm102;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Flash,
    Custom,
}

/// Compatible supply voltages for the part
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Voltage {
    V3_3,
    V5_0,
}

impl std::fmt::Display for Voltage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Voltage::V3_3 => write!(f, "3.3V"),
            Voltage::V5_0 => write!(f, "5.0V"),
        }
    }
}

/// Where a part keeps its customer fields, as its definition gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomerFields {
    pub customer_id: u32,
    pub operation_number: u32,
    pub customer_option: u32,
    pub security: u32,
    pub serial_number: u32,
}

impl CustomerFields {
    /// The information block byte that locks the boot ROM. A whole-chip erase mode 2 leaves it
    /// locked; writing 0 in the same session opens the boot ROM for writing and reading.
    pub const fn boot_rom_lock(&self) -> u32 {
        self.customer_id + 0x100
    }
}

#[derive(Debug, Clone)]
pub struct OptionInfo {
    pub byte_index: usize,
    pub bits_start: usize,
    pub bits_end: usize,
    pub editable: bool,
    pub states: IndexMap<u8, &'static str>,
}

pub type Options = IndexMap<&'static str, OptionInfo>;

/// Parsed option with its current value and description
#[derive(Debug, Clone)]
pub struct ParsedOption {
    pub name: &'static str,
    pub byte_index: usize,
    pub bits_start: usize,
    pub bits_end: usize,
    pub editable: bool,
    pub raw_value: u8,
    pub description: Option<&'static str>,
}

/// Parse code options bytes using the provided options metadata
pub fn parse_code_options(code_options: &[u8], options: &Options) -> Vec<ParsedOption> {
    let mut parsed = Vec::new();

    for (name, info) in options {
        if info.byte_index >= code_options.len() {
            continue;
        }

        let byte = code_options[info.byte_index];
        let bit_count = info.bits_end - info.bits_start + 1;
        let mask = (1u8 << bit_count) - 1;
        let raw_value = (byte >> info.bits_start) & mask;

        let description = info.states.get(&raw_value).copied();

        parsed.push(ParsedOption {
            name,
            byte_index: info.byte_index,
            bits_start: info.bits_start,
            bits_end: info.bits_end,
            editable: info.editable,
            raw_value,
            description,
        });
    }

    parsed
}

/// Format parsed options for user-friendly display as a table
pub fn format_parsed_options(parsed: &[ParsedOption]) -> String {
    if parsed.is_empty() {
        return String::new();
    }

    // Calculate column widths
    let name_width = parsed
        .iter()
        .map(|o| o.name.len())
        .max()
        .unwrap_or(4)
        .max(4);
    let desc_width = parsed
        .iter()
        .map(|o| o.description.unwrap_or("(unknown)").len())
        .max()
        .unwrap_or(11)
        .max(11);

    let mut output = String::new();

    // Header
    output.push_str(&format!(
        "{:<name_width$}  {:>5}  {:>8}  {:<desc_width$}\n",
        "Name",
        "Value",
        "Editable",
        "Description",
        name_width = name_width,
        desc_width = desc_width
    ));

    // Separator
    output.push_str(&format!(
        "{:-<name_width$}  {:->5}  {:->8}  {:-<desc_width$}\n",
        "",
        "",
        "",
        "",
        name_width = name_width,
        desc_width = desc_width
    ));

    // Rows
    for opt in parsed {
        let desc = opt.description.unwrap_or("(unknown)");
        let editable = if opt.editable { "yes" } else { "no" };
        output.push_str(&format!(
            "{:<name_width$}  {:>5}  {:>8}  {}\n",
            opt.name,
            opt.raw_value,
            editable,
            desc,
            name_width = name_width
        ));
    }

    output
}

/// The programming protocol a part speaks, numbered as in the vendor's part files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ChipType {
    Type0 = 0,
    Type2 = 2,
    Type4 = 4,
    Type7 = 7,
}

impl ChipType {
    pub const fn code(self) -> u8 {
        self as u8
    }
}

/// Where a part keeps its customer fields, code options and protection record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CustomBlock {
    /// In code flash, at the addresses the part gives.
    Code = 0,
    /// In the last 64 bytes of code flash.
    CodeEnd = 1,
    /// In the information block, from 0x0800.
    Info0800 = 2,
    /// In the information block, from 0x1000.
    Info1000 = 3,
    /// In the information block, from 0x2000.
    Info2000 = 4,
}

impl CustomBlock {
    pub const fn code(self) -> u8 {
        self as u8
    }
}

/// Which protection features a part has and how its protection record is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SecurityLevel {
    Level0 = 0,
    Level1 = 1,
    Level2 = 2,
    Level3 = 3,
    Level4 = 4,
    Level5 = 5,
}

impl SecurityLevel {
    pub const fn code(self) -> u8 {
        self as u8
    }

    pub const fn has_password(self) -> bool {
        match self {
            Self::Level0 | Self::Level1 => false,
            Self::Level2 | Self::Level3 | Self::Level4 | Self::Level5 => true,
        }
    }
}

/// The size of one erasable sector of code flash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectorSize {
    S512,
    S1024,
    S2048,
}

impl SectorSize {
    pub const fn bytes(self) -> usize {
        match self {
            Self::S512 => 512,
            Self::S1024 => 1024,
            Self::S2048 => 2048,
        }
    }
}

/// A part's code option bytes: the values a blank part gets, and which bits the user may change
/// (mask bit 1). Parts with eight bytes keep the upper four apart from the first four.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeOptions {
    Four { defaults: [u8; 4], mask: [u8; 4] },
    Eight { defaults: [u8; 8], mask: [u8; 8] },
}

impl CodeOptions {
    pub const fn count(&self) -> usize {
        match self {
            Self::Four { .. } => 4,
            Self::Eight { .. } => 8,
        }
    }

    pub fn defaults(&self) -> &[u8] {
        match self {
            Self::Four { defaults, .. } => defaults,
            Self::Eight { defaults, .. } => defaults,
        }
    }

    pub fn mask(&self) -> &[u8] {
        match self {
            Self::Four { mask, .. } => mask,
            Self::Eight { mask, .. } => mask,
        }
    }

    /// The fixed bits of the upper four bytes, on parts that have them.
    pub fn upper_fixed(&self) -> Option<[u8; 4]> {
        match self {
            Self::Four { .. } => None,
            Self::Eight { defaults, mask } => {
                Some(std::array::from_fn(|i| defaults[4 + i] & !mask[4 + i]))
            }
        }
    }
}

pub struct Part {
    pub part_number: [u8; 5],
    pub chip_type: ChipType,
    pub custom_block: CustomBlock,
    pub flash_size: usize,
    pub eeprom_size: usize,
    pub code_options: CodeOptions,
    pub jtag_id: u16,
    pub sector_size: SectorSize,
    pub security_level: SecurityLevel,
    pub bank_type: bool,
    /// `.gpt` RESETPIN: the reset line level the programmer holds during entry.
    pub reset_pin: bool,
    /// `.gpt` EraseDelay, in 10 ms units; 0 means the programmer's own 300 ms.
    pub erase_delay: u8,
    /// `.gpt` Frequency_Division: overrides the single-wire speed the programmer negotiates.
    pub frequency_division: u8,
    /// `.gpt` WriterCapacity: the feature bits ProWriter gates its options on.
    pub writer_capacity: u32,
    /// `.gpt` IAP: the part can reserve a boot (ISP) area.
    pub iap: bool,
    /// `.gpt` ISPSIZE in bytes, before any option-byte rewrite.
    pub isp_size: u32,
    /// `.gpt` ChipVersion.
    pub chip_version: u32,
    /// `.gpt` PartNumAddress.
    pub part_num_address: Option<u32>,
    /// `None` on a part whose definition gives no field addresses.
    pub fields: Option<CustomerFields>,
    pub compatible_voltages: &'static [Voltage],
    pub options: fn() -> Options,
    pub security_record_format: SecurityRecordFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityRecordFormat {
    None,
    Record19,
}

impl SecurityRecordFormat {
    pub const fn byte_len(self) -> usize {
        match self {
            Self::None => 0,
            Self::Record19 => 0x19,
        }
    }
}

/// Code runs from 0 to `code_end`, the data EEPROM hole from there to `boot_start`, and the boot
/// (ISP) area from there to `flash_size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlashLayout {
    pub code_end: usize,
    pub boot_start: usize,
    pub flash_size: usize,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum FlashLayoutError {
    #[error("The image has data at {addr:#x}, but flash from {start:#x} to {end:#x} is reserved for the data EEPROM by the code options")]
    EepromHole {
        addr: usize,
        start: usize,
        end: usize,
    },
    #[error("The image has data at {addr:#x}, in the boot (ISP) area that the code options reserve from {start:#x}; sinodude cannot write it on this part")]
    BootArea { addr: usize, start: usize },
}

impl FlashLayout {
    /// How much of `image` to program, or the first byte of it that has nowhere to go. Blank
    /// (0x00 or 0xff) data over a reserved area is left out.
    pub fn writable_len(&self, image: &[u8]) -> Result<usize, FlashLayoutError> {
        let len = image.len().min(self.flash_size);
        let data_at = |range: std::ops::Range<usize>| {
            let range = range.start.min(len)..range.end.min(len);
            image[range.clone()]
                .iter()
                .position(|&b| b != 0x00 && b != 0xff)
                .map(|offset| range.start + offset)
        };
        if let Some(addr) = data_at(self.code_end..self.boot_start) {
            return Err(FlashLayoutError::EepromHole {
                addr,
                start: self.code_end,
                end: self.boot_start,
            });
        }
        if let Some(addr) = data_at(self.boot_start..self.flash_size) {
            return Err(FlashLayoutError::BootArea {
                addr,
                start: self.boot_start,
            });
        }
        Ok(self.code_end.min(len))
    }
}

impl Part {
    /// Returns true if options are stored in flash memory.
    pub fn options_in_flash(&self) -> bool {
        match self.custom_block {
            CustomBlock::Code | CustomBlock::CodeEnd => true,
            CustomBlock::Info0800 | CustomBlock::Info1000 | CustomBlock::Info2000 => false,
        }
    }

    /// Returns the region for reading options.
    pub fn options_region(&self) -> Region {
        if self.options_in_flash() {
            Region::Flash
        } else {
            Region::Custom
        }
    }

    /// Where the boot ROM of a part that has one sits in the information block. It is a memory of
    /// its own: the code flash at the same addresses is ordinary flash.
    pub fn boot_rom(&self) -> Option<std::ops::Range<u32>> {
        if !self.iap || self.isp_size == 0 {
            return None;
        }
        let top = (self.flash_size as u32).next_multiple_of(0x10000);
        Some(top - self.isp_size..top)
    }

    /// The information block byte that locks the boot ROM. A whole-chip erase mode 2 leaves it
    /// locked; writing 0 in the same session opens the boot ROM for writing and reading.
    /// Where the part keeps its SSP inhibit setting, if it has one.
    pub fn ssp_inhibit(&self) -> SspInhibit {
        match self.security_level {
            SecurityLevel::Level0 | SecurityLevel::Level1 | SecurityLevel::Level2 => {
                SspInhibit::None
            }
            SecurityLevel::Level3 | SecurityLevel::Level5 => SspInhibit::Flag,
            SecurityLevel::Level4 => SspInhibit::PerGroup,
        }
    }

    /// The boot (ISP) and data EEPROM sizes a ChipType 7 part takes from option byte 7, in bytes.
    pub fn option_area_sizes(&self, options: &[u8]) -> Option<(usize, usize)> {
        if self.chip_type != ChipType::Type7 || self.jtag_id == 0x3213 || options.len() < 8 {
            return None;
        }
        let size = |nibble: u8, unit: usize| match nibble {
            0..=8 => usize::from(8 - nibble) * unit,
            _ => 0,
        };
        Some((size(options[7] >> 4, 0x400), size(options[7] & 0x0f, 0x200)))
    }

    /// Where code can go in flash. ChipType 7 parts take a boot (ISP) area off the top of the flash
    /// address space and a data EEPROM hole below it, both sized by option byte 7.
    /// Flash the code may use. Parts with custom block 1 keep their option fields in the last 64
    /// bytes of flash.
    pub fn code_size(&self) -> usize {
        if self.custom_block == CustomBlock::CodeEnd {
            self.flash_size - 0x40
        } else {
            self.flash_size
        }
    }

    pub fn flash_layout(&self, options: &[u8]) -> FlashLayout {
        let all = FlashLayout {
            code_end: self.code_size(),
            boot_start: self.code_size(),
            flash_size: self.code_size(),
        };
        let Some((isp, eeprom)) = self.option_area_sizes(options) else {
            return all;
        };
        let cap: usize = if self.flash_size > 0x10000 {
            0x20000
        } else if self.flash_size > 0x8000 {
            0x10000
        } else {
            0x8000
        };
        FlashLayout {
            code_end: self.flash_size.min(cap.saturating_sub(eeprom + isp)),
            boot_start: self.flash_size.min(cap.saturating_sub(isp)),
            ..all
        }
    }

    /// Returns the security region length for this part.
    pub fn sectors_per_protect_bit(&self) -> usize {
        if self.security_level == SecurityLevel::Level3 {
            return 4;
        }
        match self.chip_type {
            ChipType::Type0 => 1,
            ChipType::Type2 | ChipType::Type4 => 2,
            ChipType::Type7 => 8,
        }
    }

    pub fn protect_group_size(&self) -> usize {
        self.sector_size.bytes() * self.sectors_per_protect_bit()
    }

    pub fn protect_group_count(&self) -> usize {
        let sectors = self.flash_size.div_ceil(self.sector_size.bytes());
        sectors
            .div_ceil(self.sectors_per_protect_bit())
            .min(MAX_PROTECT_GROUPS)
    }

    /// True when the geometry needs more groups than the 16 bitmap bytes of a 25-byte record can
    /// hold. [`Self::protect_group_count`] clamps, so acting on such a part would silently leave
    /// everything past group 31 unprotected.
    pub fn protection_exceeds_record(&self) -> bool {
        self.flash_size
            .div_ceil(self.sector_size.bytes())
            .div_ceil(self.sectors_per_protect_bit())
            > MAX_PROTECT_GROUPS
    }

    pub fn build_protection_record(
        &self,
        read_protect: &[bool],
        write_protect: &[bool],
        ssp_inhibit: &[bool],
        flags: u8,
        password: &[u8; 6],
    ) -> Vec<u8> {
        let mut record = vec![0u8; PROTECTION_RECORD_LEN];
        let groups = self.protect_group_count();

        for group in 0..groups {
            let r = read_protect.get(group).copied().unwrap_or(false);
            let w = write_protect.get(group).copied().unwrap_or(false);
            let mut nibble = 0u8;
            if r {
                nibble |= 0b0011;
            }
            if w {
                nibble |= if self.security_level == SecurityLevel::Level4 {
                    0b1000
                } else {
                    0b1100
                };
            }
            if self.ssp_inhibit() == SspInhibit::PerGroup
                && ssp_inhibit.get(group).copied().unwrap_or(false)
            {
                nibble |= 0b0100;
            }
            let bit = group * 4;
            record[bit / 8] |= nibble << (bit % 8);
        }

        record[PROTECTION_FLAG_OFFSET] = flags;
        record[PROTECTION_PASSWORD_OFFSET..PROTECTION_PASSWORD_OFFSET + PROTECTION_PASSWORD_LEN]
            .copy_from_slice(password);

        record
    }

    /// Read protection, write protection and SSP inhibit, per group.
    pub fn decode_protection_record(&self, record: &[u8]) -> (Vec<bool>, Vec<bool>, Vec<bool>) {
        let groups = self.protect_group_count();
        let mut read_protect = vec![false; groups];
        let mut write_protect = vec![false; groups];
        let mut ssp_inhibit = vec![false; groups];

        for group in 0..groups {
            let bit = group * 4;
            let Some(&byte) = record.get(bit / 8) else {
                break;
            };
            let nibble = (byte >> (bit % 8)) & 0x0f;
            read_protect[group] = nibble & 0b0001 != 0;
            write_protect[group] = if self.security_level == SecurityLevel::Level4 {
                nibble & 0b1000 != 0
            } else {
                nibble & 0b0100 != 0
            };
            ssp_inhibit[group] = self.ssp_inhibit() == SspInhibit::PerGroup && nibble & 0b0100 != 0;
        }

        (read_protect, write_protect, ssp_inhibit)
    }

    pub fn security_length(&self) -> usize {
        if self.security_record_format != SecurityRecordFormat::None {
            return self.security_record_format.byte_len();
        }
        self.fields
            .map_or(0, |f| (f.serial_number - f.security) as usize)
    }

    /// Returns the non-editable default bits for the upper code options (bytes 4+).
    /// Returns None if option_byte_count <= 4.
    /// The first upper option byte of `options` that differs from the part's fixed bits, with
    /// those bits and the value they must have. The fixed bits of the upper bytes are written
    /// right after a mass erase, so a different value cannot be programmed.
    pub fn fixed_option_bits_changed(&self, options: &[u8]) -> Option<(usize, u8, u8)> {
        let fixed = self.code_options.upper_fixed()?;
        let mask = self.code_options.mask();
        (4..options.len().min(8)).find_map(|i| {
            let bits = !mask[i];
            let want = fixed[i - 4];
            (options[i] & bits != want).then_some((i, bits, want))
        })
    }

    pub fn upper_code_option_defaults(&self) -> Option<Vec<u8>> {
        self.code_options.upper_fixed().map(|fixed| fixed.to_vec())
    }
}

pub static PARTS: phf::Map<&'static str, &'static Part> = phf_map! {
    "adc2015" => &adc2015::PART,
    "ch6935a" => &ch6935a::PART,
    "chks011" => &chks011::PART,
    "chks012" => &chks012::PART,
    "cm7916" => &cm7916::PART,
    "gs16lf601" => &gs16lf601::PART,
    "gs16lf602a" => &gs16lf602a::PART,
    "gs16lf603a" => &gs16lf603a::PART,
    "gs16lf606" => &gs16lf606::PART,
    "gs16lf607" => &gs16lf607::PART,
    "gs16lf608" => &gs16lf608::PART,
    "gs16lf609a" => &gs16lf609a::PART,
    "gs16lf611" => &gs16lf611::PART,
    "gs16lf612" => &gs16lf612::PART,
    "gs16lf614" => &gs16lf614::PART,
    "gs16lf615" => &gs16lf615::PART,
    "gs16lf616" => &gs16lf616::PART,
    "gs16lf617" => &gs16lf617::PART,
    "hea08f20" => &hea08f20::PART,
    "hea08f28a" => &hea08f28a::PART,
    "hp60207" => &hp60207::PART,
    "hp60307" => &hp60307::PART,
    "hp60405" => &hp60405::PART,
    "hp60908" => &hp60908::PART,
    "jym0532" => &jym0532::PART,
    "jym0564" => &jym0564::PART,
    "mcf8014" => &mcf8014::PART,
    "md001" => &md001::PART,
    "mf1101h" => &mf1101h::PART,
    "ps2024" => &ps2024::PART,
    "qf9408" => &qf9408::PART,
    "sh366002" => &sh366002::PART,
    "sh366006" => &sh366006::PART,
    "sh39f003" => &sh39f003::PART,
    "sh39f003a" => &sh39f003a::PART,
    "sh39f004" => &sh39f004::PART,
    "sh39f005" => &sh39f005::PART,
    "sh39f323" => &sh39f323::PART,
    "sh39f323a" => &sh39f323a::PART,
    "sh39f323c" => &sh39f323c::PART,
    "sh39f325" => &sh39f325::PART,
    "sh39f325a" => &sh39f325a::PART,
    "sh39f325c" => &sh39f325c::PART,
    "sh39f3510" => &sh39f3510::PART,
    "sh39f5005" => &sh39f5005::PART,
    "sh39f5007" => &sh39f5007::PART,
    "sh68f091" => &sh68f091::PART,
    "sh68f093" => &sh68f093::PART,
    "sh68f093c" => &sh68f093c::PART,
    "sh68f097" => &sh68f097::PART,
    "sh68f097b" => &sh68f097b::PART,
    "sh68f097w" => &sh68f097w::PART,
    "sh68f1000" => &sh68f1000::PART,
    "sh68f1001" => &sh68f1001::PART,
    "sh68f1002" => &sh68f1002::PART,
    "sh68f83" => &sh68f83::PART,
    "sh68f86" => &sh68f86::PART,
    "sh68f88" => &sh68f88::PART,
    "sh68f881" => &sh68f881::PART,
    "sh68f881w" => &sh68f881w::PART,
    "sh68f88h" => &sh68f88h::PART,
    "sh68f89" => &sh68f89::PART,
    "sh68f90" => &sh68f90::PART,
    "sh68f90a" => &sh68f90a::PART,
    "sh68f902" => &sh68f902::PART,
    "sh68f902a" => &sh68f902a::PART,
    "sh68f903a" => &sh68f903a::PART,
    "sh68f91" => &sh68f91::PART,
    "sh79f081" => &sh79f081::PART,
    "sh79f0819" => &sh79f0819::PART,
    "sh79f0819a" => &sh79f0819a::PART,
    "sh79f081a" => &sh79f081a::PART,
    "sh79f081b" => &sh79f081b::PART,
    "sh79f082" => &sh79f082::PART,
    "sh79f083" => &sh79f083::PART,
    "sh79f083a" => &sh79f083a::PART,
    "sh79f083b" => &sh79f083b::PART,
    "sh79f084a" => &sh79f084a::PART,
    "sh79f084b" => &sh79f084b::PART,
    "sh79f085" => &sh79f085::PART,
    "sh79f086" => &sh79f086::PART,
    "sh79f088" => &sh79f088::PART,
    "sh79f088b" => &sh79f088b::PART,
    "sh79f089" => &sh79f089::PART,
    "sh79f161" => &sh79f161::PART,
    "sh79f1611" => &sh79f1611::PART,
    "sh79f1612" => &sh79f1612::PART,
    "sh79f1612a" => &sh79f1612a::PART,
    "sh79f1612b" => &sh79f1612b::PART,
    "sh79f1614" => &sh79f1614::PART,
    "sh79f1615" => &sh79f1615::PART,
    "sh79f1616" => &sh79f1616::PART,
    "sh79f1616b" => &sh79f1616b::PART,
    "sh79f1617" => &sh79f1617::PART,
    "sh79f1617a" => &sh79f1617a::PART,
    "sh79f1618" => &sh79f1618::PART,
    "sh79f1618a" => &sh79f1618a::PART,
    "sh79f1619" => &sh79f1619::PART,
    "sh79f1619a" => &sh79f1619a::PART,
    "sh79f1619b" => &sh79f1619b::PART,
    "sh79f161a" => &sh79f161a::PART,
    "sh79f161b" => &sh79f161b::PART,
    "sh79f162" => &sh79f162::PART,
    "sh79f1620" => &sh79f1620::PART,
    "sh79f1620b" => &sh79f1620b::PART,
    "sh79f1621" => &sh79f1621::PART,
    "sh79f1621a" => &sh79f1621a::PART,
    "sh79f1622" => &sh79f1622::PART,
    "sh79f1623" => &sh79f1623::PART,
    "sh79f1624a" => &sh79f1624a::PART,
    "sh79f1624b" => &sh79f1624b::PART,
    "sh79f1625" => &sh79f1625::PART,
    "sh79f1627" => &sh79f1627::PART,
    "sh79f1627a" => &sh79f1627a::PART,
    "sh79f1628" => &sh79f1628::PART,
    "sh79f163" => &sh79f163::PART,
    "sh79f1630" => &sh79f1630::PART,
    "sh79f1631" => &sh79f1631::PART,
    "sh79f1633" => &sh79f1633::PART,
    "sh79f164" => &sh79f164::PART,
    "sh79f1640" => &sh79f1640::PART,
    "sh79f165" => &sh79f165::PART,
    "sh79f166" => &sh79f166::PART,
    "sh79f166a" => &sh79f166a::PART,
    "sh79f166b" => &sh79f166b::PART,
    "sh79f166c" => &sh79f166c::PART,
    "sh79f168" => &sh79f168::PART,
    "sh79f169" => &sh79f169::PART,
    "sh79f169b" => &sh79f169b::PART,
    "sh79f2201" => &sh79f2201::PART,
    "sh79f2202" => &sh79f2202::PART,
    "sh79f2202a" => &sh79f2202a::PART,
    "sh79f2203" => &sh79f2203::PART,
    "sh79f2203a" => &sh79f2203a::PART,
    "sh79f2204" => &sh79f2204::PART,
    "sh79f2206" => &sh79f2206::PART,
    "sh79f2206a" => &sh79f2206a::PART,
    "sh79f2211" => &sh79f2211::PART,
    "sh79f2221" => &sh79f2221::PART,
    "sh79f2401" => &sh79f2401::PART,
    "sh79f2601" => &sh79f2601::PART,
    "sh79f2603" => &sh79f2603::PART,
    "sh79f2611" => &sh79f2611::PART,
    "sh79f32" => &sh79f32::PART,
    "sh79f321" => &sh79f321::PART,
    "sh79f3212" => &sh79f3212::PART,
    "sh79f3212w" => &sh79f3212w::PART,
    "sh79f3213" => &sh79f3213::PART,
    "sh79f3213a" => &sh79f3213a::PART,
    "sh79f3214" => &sh79f3214::PART,
    "sh79f3215" => &sh79f3215::PART,
    "sh79f3218" => &sh79f3218::PART,
    "sh79f3221" => &sh79f3221::PART,
    "sh79f3252" => &sh79f3252::PART,
    "sh79f326" => &sh79f326::PART,
    "sh79f326a" => &sh79f326a::PART,
    "sh79f328" => &sh79f328::PART,
    "sh79f3281" => &sh79f3281::PART,
    "sh79f3281a" => &sh79f3281a::PART,
    "sh79f3283" => &sh79f3283::PART,
    "sh79f3283a" => &sh79f3283a::PART,
    "sh79f3284" => &sh79f3284::PART,
    "sh79f3285" => &sh79f3285::PART,
    "sh79f328a" => &sh79f328a::PART,
    "sh79f329" => &sh79f329::PART,
    "sh79f329a" => &sh79f329a::PART,
    "sh79f64" => &sh79f64::PART,
    "sh79f6412" => &sh79f6412::PART,
    "sh79f6413" => &sh79f6413::PART,
    "sh79f642" => &sh79f642::PART,
    "sh79f6421" => &sh79f6421::PART,
    "sh79f6428" => &sh79f6428::PART,
    "sh79f6428a" => &sh79f6428a::PART,
    "sh79f642b" => &sh79f642b::PART,
    "sh79f6431" => &sh79f6431::PART,
    "sh79f6432" => &sh79f6432::PART,
    "sh79f6433" => &sh79f6433::PART,
    "sh79f6436" => &sh79f6436::PART,
    "sh79f6441" => &sh79f6441::PART,
    "sh79f6442" => &sh79f6442::PART,
    "sh79f6461" => &sh79f6461::PART,
    "sh79f6470" => &sh79f6470::PART,
    "sh79f6481" => &sh79f6481::PART,
    "sh79f6481a" => &sh79f6481a::PART,
    "sh79f6482" => &sh79f6482::PART,
    "sh79f6483" => &sh79f6483::PART,
    "sh79f6484" => &sh79f6484::PART,
    "sh79f6485" => &sh79f6485::PART,
    "sh79f6486" => &sh79f6486::PART,
    "sh79f6488" => &sh79f6488::PART,
    "sh79f6489" => &sh79f6489::PART,
    "sh79f6489h" => &sh79f6489h::PART,
    "sh79f649" => &sh79f649::PART,
    "sh79f7010" => &sh79f7010::PART,
    "sh79f7011a" => &sh79f7011a::PART,
    "sh79f7012" => &sh79f7012::PART,
    "sh79f7013a" => &sh79f7013a::PART,
    "sh79f7015" => &sh79f7015::PART,
    "sh79f7016" => &sh79f7016::PART,
    "sh79f7017" => &sh79f7017::PART,
    "sh79f7019a" => &sh79f7019a::PART,
    "sh79f7019f" => &sh79f7019f::PART,
    "sh79f7021a" => &sh79f7021a::PART,
    "sh79f7022" => &sh79f7022::PART,
    "sh79f7099" => &sh79f7099::PART,
    "sh79f7416" => &sh79f7416::PART,
    "sh79f9010" => &sh79f9010::PART,
    "sh79f9202" => &sh79f9202::PART,
    "sh79f9203" => &sh79f9203::PART,
    "sh79f9204" => &sh79f9204::PART,
    "sh79f9206" => &sh79f9206::PART,
    "sh79f9209" => &sh79f9209::PART,
    "sh79f9211" => &sh79f9211::PART,
    "sh79f9212" => &sh79f9212::PART,
    "sh79f9219" => &sh79f9219::PART,
    "sh79f9230" => &sh79f9230::PART,
    "sh79f9258" => &sh79f9258::PART,
    "sh79f9259" => &sh79f9259::PART,
    "sh79f9260" => &sh79f9260::PART,
    "sh79f9260a" => &sh79f9260a::PART,
    "sh79f9261" => &sh79f9261::PART,
    "sh79f9262" => &sh79f9262::PART,
    "sh79f9263" => &sh79f9263::PART,
    "sh79f9263a" => &sh79f9263a::PART,
    "sh79f9267" => &sh79f9267::PART,
    "sh79f9269" => &sh79f9269::PART,
    "sh79f9270" => &sh79f9270::PART,
    "sh79f9271" => &sh79f9271::PART,
    "sh79f9272" => &sh79f9272::PART,
    "sh79f9273" => &sh79f9273::PART,
    "sh79f9401" => &sh79f9401::PART,
    "sh79f9402" => &sh79f9402::PART,
    "sh79f9403" => &sh79f9403::PART,
    "sh79f9404" => &sh79f9404::PART,
    "sh79f9405" => &sh79f9405::PART,
    "sh79f9406" => &sh79f9406::PART,
    "sh79f9407" => &sh79f9407::PART,
    "sh79f9408" => &sh79f9408::PART,
    "sh79f9409" => &sh79f9409::PART,
    "sh79f9410" => &sh79f9410::PART,
    "sh79f9412" => &sh79f9412::PART,
    "sh79f9415" => &sh79f9415::PART,
    "sh79f9420" => &sh79f9420::PART,
    "sh79f9421" => &sh79f9421::PART,
    "sh79f9460" => &sh79f9460::PART,
    "sh79f9461" => &sh79f9461::PART,
    "sh79f9461a" => &sh79f9461a::PART,
    "sh79f9462" => &sh79f9462::PART,
    "sh79f9462a" => &sh79f9462a::PART,
    "sh79f9463" => &sh79f9463::PART,
    "sh79f9463a" => &sh79f9463a::PART,
    "sh79f9468" => &sh79f9468::PART,
    "sh79f9476" => &sh79f9476::PART,
    "sh79f9601" => &sh79f9601::PART,
    "sh79f9602" => &sh79f9602::PART,
    "sh79f9603" => &sh79f9603::PART,
    "sh79f9604" => &sh79f9604::PART,
    "sh79f9608" => &sh79f9608::PART,
    "sh79f9611" => &sh79f9611::PART,
    "sh79f9612" => &sh79f9612::PART,
    "sh79f9660" => &sh79f9660::PART,
    "sh79f9661" => &sh79f9661::PART,
    "sh79f9661a" => &sh79f9661a::PART,
    "sh79f9662" => &sh79f9662::PART,
    "sh79f9670" => &sh79f9670::PART,
    "sh79f9801" => &sh79f9801::PART,
    "sh79m081a" => &sh79m081a::PART,
    "sh79m083a" => &sh79m083a::PART,
    "sh79m083b" => &sh79m083b::PART,
    "sh79m084b" => &sh79m084b::PART,
    "sh79m1612b" => &sh79m1612b::PART,
    "sh79m1634" => &sh79m1634::PART,
    "sh79m9266" => &sh79m9266::PART,
    "sh79m9280" => &sh79m9280::PART,
    "sh79m9413" => &sh79m9413::PART,
    "sh79m9464" => &sh79m9464::PART,
    "sh79m9606" => &sh79m9606::PART,
    "sh79m9607" => &sh79m9607::PART,
    "sh79m9607a" => &sh79m9607a::PART,
    "sh79m9613" => &sh79m9613::PART,
    "sh86295" => &sh86295::PART,
    "sh86313" => &sh86313::PART,
    "sh86315" => &sh86315::PART,
    "sh86331" => &sh86331::PART,
    "sh86f6601" => &sh86f6601::PART,
    "sh86f7061" => &sh86f7061::PART,
    "sh86f7066" => &sh86f7066::PART,
    "sh86f7066w" => &sh86f7066w::PART,
    "sh86f7086" => &sh86f7086::PART,
    "sh86f7088" => &sh86f7088::PART,
    "sh87f8941" => &sh87f8941::PART,
    "sh88f2049" => &sh88f2049::PART,
    "sh88f2051" => &sh88f2051::PART,
    "sh88f2051a" => &sh88f2051a::PART,
    "sh88f2051b" => &sh88f2051b::PART,
    "sh88f4051" => &sh88f4051::PART,
    "sh88f4051a" => &sh88f4051a::PART,
    "sh88f4051b" => &sh88f4051b::PART,
    "sh88f48" => &sh88f48::PART,
    "sh88f516" => &sh88f516::PART,
    "sh88f54" => &sh88f54::PART,
    "sh88f6161" => &sh88f6161::PART,
    "sh88f6162" => &sh88f6162::PART,
    "sh88f6163" => &sh88f6163::PART,
    "sh89f52" => &sh89f52::PART,
    "sh99f01" => &sh99f01::PART,
    "sh99f201" => &sh99f201::PART,
    "sh99f201b" => &sh99f201b::PART,
    "sh99f221" => &sh99f221::PART,
    "xa2000" => &xa2000::PART,
    "zm102" => &zm102::PART,
};

/// Find all part names that match a given JTAG ID
pub fn find_parts_by_jtag_id(jtag_id: u16) -> Vec<&'static str> {
    PARTS
        .entries()
        .filter(|(_, part)| part.jtag_id == jtag_id)
        .map(|(name, _)| *name)
        .collect()
}

/// Find all part names that match a given part number
pub fn find_parts_by_part_number(part_number: &[u8; 5]) -> Vec<&'static str> {
    PARTS
        .entries()
        .filter(|(_, part)| &part.part_number == part_number)
        .map(|(name, _)| *name)
        .collect()
}

#[cfg(test)]
mod protection_tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn sh68f89_factory_record_round_trips() {
        let part = &sh68f89::PART;
        assert_eq!(part.sectors_per_protect_bit(), 4);
        assert_eq!(part.protect_group_size(), 0x1000);
        assert_eq!(part.protect_group_count(), 16);

        let protected = [1usize, 2, 5, 6, 9, 10, 13];
        let mut read = vec![false; 16];
        for &g in &protected {
            read[g] = true;
        }
        let write = vec![false; 16];

        let record = part.build_protection_record(&read, &write, &[], 0, &[0u8; 6]);
        assert_eq!(record.len(), PROTECTION_RECORD_LEN);
        assert_eq!(
            &record[..8],
            &[0x30, 0x03, 0x30, 0x03, 0x30, 0x03, 0x30, 0x00]
        );
        assert_eq!(record[0x10], 0x00);
        assert!(record[8..0x10].iter().all(|&b| b == 0));
        assert!(record[0x11..].iter().all(|&b| b == 0));

        let (decoded_read, decoded_write, _) = part.decode_protection_record(&record);
        assert_eq!(decoded_read, read);
        assert_eq!(decoded_write, write);
    }

    #[test]
    fn fields_in_flash_are_kept_out_of_the_code_image() {
        let part = &md001::PART;
        assert_eq!(part.options_region(), Region::Flash);
        assert_eq!(part.code_size(), 0x3fc0);
        let image = vec![0x5a; part.flash_size];
        assert_eq!(part.flash_layout(&[]).writable_len(&image), Ok(0x3fc0));
        assert_eq!(sh68f89::PART.code_size(), sh68f89::PART.flash_size);
    }

    #[test]
    fn changed_fixed_bits_of_the_upper_options_are_found() {
        let part = &sh68f902::PART;
        assert_eq!(
            part.fixed_option_bits_changed(&hex!("a4c063c00f000088")),
            None
        );
        assert_eq!(
            part.fixed_option_bits_changed(&hex!("a4c063c00f000086")),
            Some((7, 0xff, 0x88))
        );
        assert_eq!(part.fixed_option_bits_changed(&hex!("00000000")), None);
        assert_eq!(
            sh79f6442::PART.fixed_option_bits_changed(&hex!("0000000060000086")),
            None
        );
        assert_eq!(
            sh68f89::PART.fixed_option_bits_changed(&hex!("ffffffff")),
            None
        );
    }

    #[test]
    fn ssp_inhibit_is_a_group_bit_only_on_security_level_4() {
        let part = &sh68f90a::PART;
        assert_eq!(part.ssp_inhibit(), SspInhibit::PerGroup);
        let mut ssp = vec![false; 16];
        ssp[1] = true;
        let record = part.build_protection_record(&[], &[], &ssp, 0, &[0u8; 6]);
        assert_eq!(record[0], 0x40);
        assert_eq!(part.decode_protection_record(&record).2, ssp);

        let part = &sh68f881::PART;
        assert_eq!(part.ssp_inhibit(), SspInhibit::Flag);
        let record = part.build_protection_record(&[], &[], &ssp, 0, &[0u8; 6]);
        assert_eq!(record[0], 0);

        assert_eq!(sh79f081a::PART.ssp_inhibit(), SspInhibit::None);
    }

    #[test]
    fn sh68f90a_protect_all_matches_validated_record() {
        let part = &sh68f90a::PART;
        assert_eq!(part.security_level, SecurityLevel::Level4);
        assert_eq!(part.sectors_per_protect_bit(), 8);
        assert_eq!(part.protect_group_count(), 16);

        let all = vec![true; 16];
        let record = part.build_protection_record(&all, &all, &[], 0x33, &[0u8; 6]);

        assert!(record[..8].iter().all(|&b| b == 0xbb));
        assert_eq!(record[0x10], 0x33);

        let (r, w, _) = part.decode_protection_record(&record);
        assert_eq!(r, all);
        assert_eq!(w, all);
    }

    #[test]
    fn flash_layout_follows_option_byte_7() {
        let part = PARTS.get("sh79f6442").unwrap();
        let layout = |byte7: u8| part.flash_layout(&[0, 0, 0, 0, 0, 0, 0, byte7]);
        assert_eq!(
            (layout(0x88).code_end, layout(0x88).boot_start),
            (0x10000, 0x10000)
        );
        assert_eq!(
            (layout(0x80).code_end, layout(0x80).boot_start),
            (0xf000, 0x10000)
        );
        assert_eq!(
            (layout(0x38).code_end, layout(0x38).boot_start),
            (0xec00, 0xec00)
        );
        assert_eq!(
            (layout(0x70).code_end, layout(0x70).boot_start),
            (0xec00, 0xfc00)
        );
        assert_eq!(part.flash_layout(&[0; 4]).code_end, 0x10000);
        let other = PARTS.get("sh79f6488").unwrap();
        assert_eq!(other.flash_layout(&[0; 8]).code_end, other.flash_size);
    }

    #[test]
    fn boot_rom_sits_below_the_64k_boundary() {
        let part = PARTS.get("sh79f6488").unwrap();
        assert_eq!(part.boot_rom(), Some(0xfc00..0x10000));
        assert_eq!(part.fields.unwrap().boot_rom_lock(), 0x1100);
        let small = PARTS.get("sh79f169").unwrap();
        assert_eq!(small.boot_rom(), Some(0xfc00..0x10000));
        assert_eq!(PARTS.get("sh68f90a").unwrap().boot_rom(), None);
        assert_eq!(PARTS.get("sh68f881").unwrap().boot_rom(), None);
    }

    #[test]
    fn reserved_flash_takes_only_blank_data() {
        let part = PARTS.get("sh79f6442").unwrap();
        let layout = part.flash_layout(&[0, 0, 0, 0, 0, 0, 0, 0x70]);
        let mut image = vec![0u8; 0x10000];
        image[0x100] = 1;
        assert_eq!(layout.writable_len(&image), Ok(0xec00));
        assert_eq!(layout.writable_len(&image[..0x200]), Ok(0x200));
        image[0xfd00] = 1;
        assert_eq!(
            layout.writable_len(&image),
            Err(FlashLayoutError::BootArea {
                addr: 0xfd00,
                start: 0xfc00
            })
        );
        image[0xf000] = 1;
        assert_eq!(
            layout.writable_len(&image),
            Err(FlashLayoutError::EepromHole {
                addr: 0xf000,
                start: 0xec00,
                end: 0xfc00
            })
        );
        let open = part.flash_layout(&[0, 0, 0, 0, 0, 0, 0, 0x88]);
        assert_eq!(open.writable_len(&image), Ok(0x10000));
    }

    #[test]
    fn password_lands_at_record_offset_0x11() {
        let part = &sh68f90a::PART;
        let all = vec![true; 16];
        let pw = [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff];
        let record = part.build_protection_record(&all, &all, &[], 0x33, &pw);

        assert_eq!(
            &record[PROTECTION_PASSWORD_OFFSET..PROTECTION_PASSWORD_OFFSET + 6],
            &pw
        );
        assert!(record[PROTECTION_PASSWORD_OFFSET + 6..]
            .iter()
            .all(|&b| b == 0));
    }

    #[test]
    fn no_part_needs_more_groups_than_the_record_holds() {
        for (name, part) in PARTS.entries() {
            assert!(!part.protection_exceeds_record(), "{name}");
        }
    }

    #[test]
    fn every_part_group_count_fits_the_bitmap() {
        for (name, part) in PARTS.entries() {
            let groups = part.protect_group_count();
            assert!(
                groups <= MAX_PROTECT_GROUPS,
                "{name} reports {groups} groups"
            );
            assert!(
                groups * 4 <= PROTECTION_BITMAP_LEN * 8,
                "{name} bitmap overflows the flag byte"
            );
        }
    }

    #[test]
    fn sh79f6488_fully_read_protected_record() {
        let part = &sh79f6488::PART;
        assert_eq!(part.sectors_per_protect_bit(), 4);
        assert_eq!(part.protect_group_count(), 16);

        let all = vec![true; 16];
        let none = vec![false; 16];
        let record = part.build_protection_record(&all, &none, &[], 0, &[0u8; 6]);

        assert_eq!(&record[..8], &[0x33; 8]);
        assert_eq!(record[0x10], 0x00);

        let (r, w, _) = part.decode_protection_record(&record);
        assert_eq!(r, all);
        assert_eq!(w, none);
    }

    #[test]
    fn security_level_3_overrides_chip_type_granularity() {
        for part in PARTS.values() {
            if part.security_level == SecurityLevel::Level3 {
                assert_eq!(part.sectors_per_protect_bit(), 4, "{:?}", part.part_number);
            }
        }
    }
}
