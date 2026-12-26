// Auto-generated from GPT file for SH68F091

use super::{
    ChipType, CodeOptions, CustomBlock, Options, Part, SectorSize, SecurityLevel,
    SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("6809100000"),
    chip_type: ChipType::Type0,
    custom_block: CustomBlock::Code,
    flash_size: 16384,
    eeprom_size: 0,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("00000000"),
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
    part_num_address: Some(0xfefb),
    fields: None,
    compatible_voltages: &[Voltage::V3_3],
    options,
    security_record_format: SecurityRecordFormat::None,
};

/// Get all code options metadata
pub fn options() -> Options {
    IndexMap::new()
}
