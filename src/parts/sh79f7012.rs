// Auto-generated from GPT file for SH79F7012

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("79f7012000"),
    chip_type: ChipType::Type4,
    custom_block: CustomBlock::Info2000,
    flash_size: 131072,
    eeprom_size: 4096,
    code_options: CodeOptions::Four {
        defaults: hex!("00000080"),
        mask: hex!("0000003d"),
    },
    jtag_id: 0x7012,
    sector_size: SectorSize::S1024,
    security_level: SecurityLevel::Level3,
    bank_type: true,
    reset_pin: false,
    erase_delay: 0,
    frequency_division: 0,
    writer_capacity: 0x6d7bf,
    iap: true,
    isp_size: 3072,
    chip_version: 0,
    part_num_address: None,
    customer_id: AddressField { address: 0x2000 },
    operation_number: AddressField { address: 0x2004 },
    customer_option: AddressField { address: 0x2006 },
    security: AddressField { address: 0x200a },
    serial_number: AddressField { address: 0x203c },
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
                byte_index: 3,
                bits_start: 5,
                bits_end: 5,
                editable: true,
                states: IndexMap::from([(0, "Enable WDT function"), (1, "Disable WDT function")]),
            },
        ),
        (
            "OP_ WDTPD",
            OptionInfo {
                byte_index: 3,
                bits_start: 4,
                bits_end: 4,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable WDT function in the Power-Down mode"),
                    (1, "Enable WDT function in the Power-Down mode"),
                ]),
            },
        ),
        (
            "OP_LVREN",
            OptionInfo {
                byte_index: 3,
                bits_start: 3,
                bits_end: 3,
                editable: true,
                states: IndexMap::from([(0, "Disable LVR function"), (1, "Enable LVR function")]),
            },
        ),
        (
            "OP_LVRLE",
            OptionInfo {
                byte_index: 3,
                bits_start: 2,
                bits_end: 2,
                editable: true,
                states: IndexMap::from([(0, "4.1V LVR Level"), (1, "2.1V LVR Level")]),
            },
        ),
        (
            "OP_32KCHK",
            OptionInfo {
                byte_index: 3,
                bits_start: 0,
                bits_end: 0,
                editable: true,
                states: IndexMap::from([(0, "32K SCM enable in PD"), (1, "32K SCM disable in PD")]),
            },
        ),
    ])
}
