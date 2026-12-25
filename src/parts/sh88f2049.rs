// Auto-generated from GPT file for SH88F2049

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("79f1610000"),
    chip_type: ChipType::Type0,
    custom_block: CustomBlock::CodeEnd,
    flash_size: 16384,
    eeprom_size: 0,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("ff000000"),
    },
    jtag_id: 0x9c9c,
    sector_size: SectorSize::S2048,
    security_level: SecurityLevel::Level0,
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
            "OP_OSC",
            OptionInfo {
                byte_index: 0,
                bits_start: 0,
                bits_end: 2,
                editable: true,
                states: IndexMap::from([(0, "Internal RC oscillator"), (6, "Ceramic oscillator")]),
            },
        ),
        (
            "OP_RST",
            OptionInfo {
                byte_index: 0,
                bits_start: 5,
                bits_end: 5,
                editable: true,
                states: IndexMap::from([(0, "Pin5 used as RST pin"), (1, "Pin5 used as I/O pin")]),
            },
        ),
        (
            "OP_LVREN",
            OptionInfo {
                byte_index: 0,
                bits_start: 4,
                bits_end: 4,
                editable: true,
                states: IndexMap::from([(0, "Disable LVR function"), (1, "Enable LVR function")]),
            },
        ),
        (
            "OP_WDT",
            OptionInfo {
                byte_index: 0,
                bits_start: 3,
                bits_end: 3,
                editable: true,
                states: IndexMap::from([(0, "Disable WDT function"), (1, "Enable WDT function")]),
            },
        ),
    ])
}
