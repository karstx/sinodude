// Auto-generated from GPT file for SH79F64

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("79f6400000"),
    chip_type: ChipType::Type2,
    custom_block: CustomBlock::Info0800,
    flash_size: 65536,
    eeprom_size: 2048,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("ffff0000"),
    },
    jtag_id: 0xf640,
    sector_size: SectorSize::S1024,
    security_level: SecurityLevel::Level1,
    bank_type: true,
    reset_pin: false,
    erase_delay: 0,
    frequency_division: 0,
    writer_capacity: 0x4d7ff,
    iap: false,
    isp_size: 0,
    chip_version: 0,
    part_num_address: None,
    customer_id: AddressField { address: 0x0800 },
    operation_number: AddressField { address: 0x0804 },
    customer_option: AddressField { address: 0x0806 },
    security: AddressField { address: 0x080a },
    serial_number: AddressField { address: 0x083c },
    compatible_voltages: &[Voltage::V3_3],
    options,
    security_record_format: SecurityRecordFormat::Record19,
};

/// Get all code options metadata
pub fn options() -> Options {
    IndexMap::from([
        ("OP_LVREN", OptionInfo {
            byte_index: 0,
            bits_start: 6,
            bits_end: 6,
            editable: true,
            states: IndexMap::from([
                (0, "Disable LVR function"),
                (1, "Enable LVR function"),
            ]),
        }),
        ("OP_WDT", OptionInfo {
            byte_index: 0,
            bits_start: 5,
            bits_end: 5,
            editable: true,
            states: IndexMap::from([
                (0, "Disable WDT function"),
                (1, "Enable WDT function"),
            ]),
        }),
        ("OP_WMT", OptionInfo {
            byte_index: 0,
            bits_start: 3,
            bits_end: 4,
            editable: true,
            states: IndexMap::from([
                (0, "longest warm up time"),
                (1, "longer warm up time"),
                (2, "shorter warm up time"),
                (3, "shortest warm up time"),
            ]),
        }),
        ("OP_OSC", OptionInfo {
            byte_index: 0,
            bits_start: 0,
            bits_end: 2,
            editable: true,
            states: IndexMap::from([
                (0, "Internal RC Oscillator(8MHz)"),
                (3, "32.768kHz Crystal Oscillator at OSC, Internal RC can be enabled, OSCX shared with I/O(400kHz-8MHz)"),
                (4, "32.768kHz Crystal Oscillator at OSC, 400k ~ 12M Crystal Oscillator at OSCX"),
                (5, "Crystal Oscillator(400kHz-12MHz)"),
                (6, "Ceramic Oscillator(400kHz-12MHz)"),
                (7, "32.768kHz Crystal Oscillator at OSC, 400k ~ 12M Ceramic resonator at OSCX"),
            ]),
        }),
    ])
}
