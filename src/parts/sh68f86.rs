// Auto-generated from GPT file for SH68F86

use super::{
    ChipType, CodeOptions, CustomBlock, CustomerFields, Options, Part, SectorSize, SecurityLevel,
    SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("68f8600000"),
    chip_type: ChipType::Type2,
    custom_block: CustomBlock::Info0800,
    flash_size: 16384,
    eeprom_size: 0,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("00000000"),
    },
    jtag_id: 0xf860,
    sector_size: SectorSize::S1024,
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
    fields: Some(CustomerFields {
        customer_id: 0x0800,
        operation_number: 0x0804,
        customer_option: 0x0806,
        security: 0x080a,
        serial_number: 0x083c,
    }),
    compatible_voltages: &[Voltage::V3_3, Voltage::V5_0],
    options,
    security_record_format: SecurityRecordFormat::Record19,
};

/// Get all code options metadata
pub fn options() -> Options {
    IndexMap::new()
}
