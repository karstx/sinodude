// Auto-generated from GPT file for SH79F32

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("79f3200000"),
    chip_type: ChipType::Type0,
    custom_block: CustomBlock::CodeEnd,
    flash_size: 32768,
    eeprom_size: 0,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("ff000000"),
    },
    jtag_id: 0x9797,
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
    customer_id: AddressField { address: 0x7fc0 },
    operation_number: AddressField { address: 0x7fc4 },
    customer_option: AddressField { address: 0x7fc6 },
    security: AddressField { address: 0x7fca },
    serial_number: AddressField { address: 0x7ffc },
    compatible_voltages: &[Voltage::V5_0, Voltage::V3_3],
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
                states: IndexMap::from([
                    (0, "Internal RC Oscillator(8MHz)"),
                    (2, "External Clock(400kHz-8MHz)"),
                    (3, "32.768kHz Crystal Oscillator"),
                    (5, "Crystal/Ceramic Oscillator(400kHz-8MHz)"),
                ]),
            },
        ),
        (
            "OP_WDT",
            OptionInfo {
                byte_index: 0,
                bits_start: 7,
                bits_end: 7,
                editable: true,
                states: IndexMap::from([(0, "Disable WDT function"), (1, "Enable WDT function")]),
            },
        ),
        (
            "OP_LVREN",
            OptionInfo {
                byte_index: 0,
                bits_start: 6,
                bits_end: 6,
                editable: true,
                states: IndexMap::from([(0, "Disable LVR function"), (1, "Enable LVR function")]),
            },
        ),
        (
            "OP_LVRLE",
            OptionInfo {
                byte_index: 0,
                bits_start: 5,
                bits_end: 5,
                editable: true,
                states: IndexMap::from([(0, "Low LVR Level(2.3V)"), (1, "High LVR Level(3.1V)")]),
            },
        ),
        (
            "OP_RTC",
            OptionInfo {
                byte_index: 0,
                bits_start: 4,
                bits_end: 4,
                editable: true,
                states: IndexMap::from([(0, "Method A"), (1, "Method B")]),
            },
        ),
        (
            "OP_LCD",
            OptionInfo {
                byte_index: 0,
                bits_start: 3,
                bits_end: 3,
                editable: true,
                states: IndexMap::from([(0, "CAP LCD"), (1, "PWM LCD")]),
            },
        ),
    ])
}
