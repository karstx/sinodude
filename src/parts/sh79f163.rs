// Auto-generated from GPT file for SH79F163

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("79f1630000"),
    chip_type: ChipType::Type0,
    custom_block: CustomBlock::CodeEnd,
    flash_size: 16384,
    eeprom_size: 0,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("ff000000"),
    },
    jtag_id: 0xf163,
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
    compatible_voltages: &[Voltage::V3_3],
    options,
    security_record_format: SecurityRecordFormat::Record19,
};

/// Get all code options metadata
pub fn options() -> Options {
    IndexMap::from([
        (
            "OP_LVREN",
            OptionInfo {
                byte_index: 0,
                bits_start: 5,
                bits_end: 5,
                editable: true,
                states: IndexMap::from([(0, "Disable LVR function"), (1, "Enable LVR function")]),
            },
        ),
        (
            "OP_WDT",
            OptionInfo {
                byte_index: 0,
                bits_start: 6,
                bits_end: 7,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable WDT function"),
                    (2, "Enable WDT function exclude power-down mode"),
                    (3, "Enable WDT function include power-down mode"),
                ]),
            },
        ),
    ])
}
