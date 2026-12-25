// Auto-generated from GPT file for SH79F168

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("79f1680000"),
    chip_type: ChipType::Type2,
    custom_block: CustomBlock::CodeEnd,
    flash_size: 16384,
    eeprom_size: 0,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("ff030000"),
    },
    jtag_id: 0xf168,
    sector_size: SectorSize::S1024,
    security_level: SecurityLevel::Level1,
    bank_type: false,
    reset_pin: false,
    erase_delay: 0,
    frequency_division: 0,
    writer_capacity: 0x4d7ff,
    iap: false,
    isp_size: 0,
    chip_version: 0,
    part_num_address: None,
    customer_id: AddressField { address: 0x3fc0 },
    operation_number: AddressField { address: 0x3fc4 },
    customer_option: AddressField { address: 0x3fc6 },
    security: AddressField { address: 0x3fca },
    serial_number: AddressField { address: 0x3ffc },
    compatible_voltages: &[Voltage::V5_0],
    options,
    security_record_format: SecurityRecordFormat::Record19,
};

/// Get all code options metadata
pub fn options() -> Options {
    IndexMap::from([
        (
            "OP_RST",
            OptionInfo {
                byte_index: 0,
                bits_start: 7,
                bits_end: 7,
                editable: true,
                states: IndexMap::from([(0, "P1.5 used as RST pin"), (1, "P1.5 used as I/O pin")]),
            },
        ),
        (
            "OP_ WDT",
            OptionInfo {
                byte_index: 0,
                bits_start: 5,
                bits_end: 6,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable WDT function"),
                    (1, "Always Enable WDT function, Even in Power-Down mode"),
                    (2, "Disable WDT function"),
                    (3, "Enable WDT function, But Disable in Power-Down mode"),
                ]),
            },
        ),
        (
            "OP_WMT",
            OptionInfo {
                byte_index: 0,
                bits_start: 3,
                bits_end: 4,
                editable: true,
                states: IndexMap::from([
                    (0, "Longest warm up time"),
                    (1, "longer warm up time"),
                    (2, "shorter warm up time"),
                    (3, "shortest warm up time"),
                ]),
            },
        ),
        (
            "OP_OSC",
            OptionInfo {
                byte_index: 0,
                bits_start: 0,
                bits_end: 2,
                editable: true,
                states: IndexMap::from([
                    (0, "Internal RC Oscillator(16.6MHz)"),
                    (5, "Crystal Oscillator(400kHz-16.6MHz)"),
                    (6, "Ceramic Oscillator(400kHz-16.6MHz)"),
                ]),
            },
        ),
        (
            "OP_LVR",
            OptionInfo {
                byte_index: 1,
                bits_start: 0,
                bits_end: 1,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable LVR function"),
                    (1, "Enable LVR,LVR level=4.3V"),
                    (2, "Enable LVR,LVR level=3.4V"),
                ]),
            },
        ),
    ])
}
