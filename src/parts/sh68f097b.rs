// Auto-generated from GPT file for SH68F097B

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("68f097b000"),
    chip_type: ChipType::Type2,
    custom_block: CustomBlock::Info0800,
    flash_size: 16384,
    eeprom_size: 1024,
    code_options: CodeOptions::Four {
        defaults: hex!("a000038d"),
        mask: hex!("e0c00000"),
    },
    jtag_id: 0x166a,
    sector_size: SectorSize::S1024,
    security_level: SecurityLevel::Level2,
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
    compatible_voltages: &[Voltage::V5_0, Voltage::V3_3],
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
                bits_start: 7,
                bits_end: 7,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable WDT function"),
                    (1, "Enable WDT function (Default)"),
                ]),
            },
        ),
        (
            "OP_WDTPD",
            OptionInfo {
                byte_index: 0,
                bits_start: 6,
                bits_end: 6,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable WDT function in Power-Down mode (Default)"),
                    (1, "Enable WDT function in Power-Down mode"),
                ]),
            },
        ),
        (
            "OP_RST",
            OptionInfo {
                byte_index: 0,
                bits_start: 5,
                bits_end: 5,
                editable: true,
                states: IndexMap::from([
                    (0, "Pin 5.2 used as RST pin"),
                    (1, "Pin 5.2 used as I/O pin (Default)"),
                ]),
            },
        ),
        (
            "OP_LVREN",
            OptionInfo {
                byte_index: 1,
                bits_start: 7,
                bits_end: 7,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable LVR function (Default)"),
                    (1, "Enable LVR function"),
                ]),
            },
        ),
        (
            "OP_LVRLE",
            OptionInfo {
                byte_index: 1,
                bits_start: 6,
                bits_end: 6,
                editable: true,
                states: IndexMap::from([(0, "4.3V LVR Level (Default)"), (1, "2.1V LVR Level")]),
            },
        ),
    ])
}
