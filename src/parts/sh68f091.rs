// Auto-generated from GPT file for SH68F091

use super::{
    AddressField, ChipType, CustomBlock, Options, Part, SecurityLevel, SecurityRecordFormat,
    Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("6809100000"),
    chip_type: ChipType::Type0,
    custom_block: CustomBlock::Code,
    product_block: 0x00,
    flash_size: 16384,
    eeprom_size: 0,
    default_code_options: &hex!("00000000"),
    code_option_mask: &hex!("00000000"),
    jtag_id: 0x9c9c,
    sector_size: 2048,
    option_byte_count: 4,
    security_level: SecurityLevel::Level0,
    bank_type: 0,
    reset_pin: 0,
    erase_delay: 0,
    frequency_division: 0,
    writer_capacity: 0x4d7ff,
    iap: 0,
    isp_size: 0,
    chip_version: 0,
    part_num_address: 0xfefb,
    customer_id: AddressField { address: 0x0000 },
    operation_number: AddressField { address: 0x0000 },
    customer_option: AddressField { address: 0x0000 },
    security: AddressField { address: 0x0000 },
    serial_number: AddressField { address: 0x0000 },
    compatible_voltages: &[Voltage::V3_3],
    options,
    security_record_format: SecurityRecordFormat::None,
};

/// Get all code options metadata
pub fn options() -> Options {
    IndexMap::new()
}
