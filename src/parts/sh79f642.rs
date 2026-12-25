// Auto-generated from GPT file for SH79F642

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("79f6420000"),
    chip_type: ChipType::Type2,
    custom_block: CustomBlock::Info0800,
    flash_size: 65536,
    eeprom_size: 2048,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("e1a030c0"),
    },
    jtag_id: 0xf322,
    sector_size: SectorSize::S1024,
    security_level: SecurityLevel::Level1,
    bank_type: false,
    reset_pin: false,
    erase_delay: 0,
    frequency_division: 0,
    writer_capacity: 0x4d7ff,
    iap: true,
    isp_size: 1024,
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
        (
            "OP_ISP",
            OptionInfo {
                byte_index: 3,
                bits_start: 7,
                bits_end: 7,
                editable: true,
                states: IndexMap::from([
                    (0, "Enable ISP function(Default)"),
                    (1, "Disable ISP function"),
                ]),
            },
        ),
        (
            "OP_ISPPIN",
            OptionInfo {
                byte_index: 3,
                bits_start: 6,
                bits_end: 6,
                editable: true,
                states: IndexMap::from([
                    (0, "Enter ISP mode only when P2.1&P2.2 are low"),
                    (1, "Enter ISP mode directly"),
                ]),
            },
        ),
        (
            "OP_WDTSIDL",
            OptionInfo {
                byte_index: 2,
                bits_start: 5,
                bits_end: 5,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable WDT function in the SIDLE mode"),
                    (1, "Enable WDT function in the SIDLE mode"),
                ]),
            },
        ),
        (
            "OP_VINEN",
            OptionInfo {
                byte_index: 2,
                bits_start: 4,
                bits_end: 4,
                editable: true,
                states: IndexMap::from([(0, "P2.3 used as VIN pin"), (1, "P2.3 used as I/O pin")]),
            },
        ),
        (
            "OP_LVREN",
            OptionInfo {
                byte_index: 1,
                bits_start: 7,
                bits_end: 7,
                editable: true,
                states: IndexMap::from([(0, "Disable LVR function"), (1, "Enable LVR function")]),
            },
        ),
        (
            "OP_RTC",
            OptionInfo {
                byte_index: 1,
                bits_start: 5,
                bits_end: 5,
                editable: true,
                states: IndexMap::from([(0, "Method A"), (1, "Method B")]),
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
            "OP_WDTPD",
            OptionInfo {
                byte_index: 0,
                bits_start: 6,
                bits_end: 6,
                editable: true,
                states: IndexMap::from([
                    (0, "Disable WDT function in the PD mode"),
                    (1, "Enable WDT function in the PD mode"),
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
                states: IndexMap::from([(0, "P2.0 used as RST pin"), (1, "P2.0 used as I/O pin")]),
            },
        ),
        (
            "OP_MNM",
            OptionInfo {
                byte_index: 0,
                bits_start: 0,
                bits_end: 0,
                editable: true,
                states: IndexMap::from([(0, "Normal Mode"), (1, "Missing Neutral Mode")]),
            },
        ),
    ])
}
