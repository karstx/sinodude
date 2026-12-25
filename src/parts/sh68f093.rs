// Auto-generated from GPT file for SH68F093

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, Options, Part, SectorSize, SecurityLevel,
    SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("68f0930000"),
    chip_type: ChipType::Type2,
    custom_block: CustomBlock::CodeEnd,
    flash_size: 16384,
    eeprom_size: 0,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("00000000"),
    },
    jtag_id: 0xf093,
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
    compatible_voltages: &[Voltage::V3_3],
    options,
    security_record_format: SecurityRecordFormat::Record19,
};

/// Get all code options metadata
pub fn options() -> Options {
    IndexMap::new()
}
