// Auto-generated from GPT file for SH79F329

use super::{
    AddressField, ChipType, CustomBlock, OptionInfo, Options, Part, SecurityLevel,
    SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("36f3200000"),
    chip_type: ChipType::Type0,
    custom_block: CustomBlock::CodeEnd,
    product_block: 0x01,
    flash_size: 32768,
    eeprom_size: 0,
    default_code_options: &hex!("00000000"),
    code_option_mask: &hex!("17000000"),
    jtag_id: 0x3601,
    sector_size: 2048,
    option_byte_count: 4,
    security_level: SecurityLevel::Level0,
    bank_type: 0,
    reset_pin: 0,
    erase_delay: 0,
    frequency_division: 0,
    writer_capacity: 0x4d7ff,
    iap: 0,
    isp_size: 1024,
    chip_version: 0,
    part_num_address: 0x0,
    customer_id: AddressField { address: 0x7fc0 },
    operation_number: AddressField { address: 0x7fc4 },
    customer_option: AddressField { address: 0x7fc6 },
    security: AddressField { address: 0x7fca },
    serial_number: AddressField { address: 0x7ffc },
    compatible_voltages: &[Voltage::V3_3],
    options,
    security_record_format: SecurityRecordFormat::Record19,
};

/// Get all code options metadata
pub fn options() -> Options {
    IndexMap::from([
        (
            "OP_WDT",
            OptionInfo {
                byte_index: 0,
                bits_start: 0,
                bits_end: 0,
                editable: true,
                states: IndexMap::from([(0, "Disable WDT function"), (1, "Enable WDT function")]),
            },
        ),
        (
            "OP_LVREN",
            OptionInfo {
                byte_index: 0,
                bits_start: 1,
                bits_end: 1,
                editable: true,
                states: IndexMap::from([(0, "Disable LVR function"), (1, "Enable LVR function")]),
            },
        ),
        (
            "OP_EWDT",
            OptionInfo {
                byte_index: 0,
                bits_start: 2,
                bits_end: 2,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable WDT in PD mode"),
                    (1, "Enable WDT in PD mode"),
                ]),
            },
        ),
    ])
}
