// Auto-generated from GPT file for SH88F2051A

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("88f2051a00"),
    chip_type: ChipType::Type2,
    custom_block: CustomBlock::Info0800,
    flash_size: 4096,
    eeprom_size: 512,
    code_options: CodeOptions::Four {
        defaults: hex!("00010048"),
        mask: hex!("ffe900db"),
    },
    jtag_id: 0x083a,
    sector_size: SectorSize::S1024,
    security_level: SecurityLevel::Level1,
    bank_type: false,
    reset_pin: true,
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
        ("OP_WDT", OptionInfo {
            byte_index: 0,
            bits_start: 7,
            bits_end: 7,
            editable: true,
            states: IndexMap::from([
                (0, "Disable WDT function"),
                (1, "Enable WDT function"),
            ]),
        }),
        ("OP_ WDTPD", OptionInfo {
            byte_index: 0,
            bits_start: 6,
            bits_end: 6,
            editable: true,
            states: IndexMap::from([
                (0, "Disable WDT function in the Power-Down mode"),
                (1, "Enable WDT function in the Power-Down mode"),
            ]),
        }),
        ("OP_RST", OptionInfo {
            byte_index: 0,
            bits_start: 5,
            bits_end: 5,
            editable: true,
            states: IndexMap::from([
                (0, "Pin P4.0 used as RST pin"),
                (1, "Pin P4.0 used as I/O pin"),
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
                (0, "Internal RC oscillator (16.6MHz)"),
                (2, "external clock source (30kHz - 16.6MHz)"),
                (3, "32.768kHz crystal oscillator"),
                (5, "Crystal oscillator(400kHz - 16MHz)"),
                (6, "ceramic resonator(400kHz - 16MHz)"),
            ]),
        }),
        ("OP_LVREN", OptionInfo {
            byte_index: 1,
            bits_start: 7,
            bits_end: 7,
            editable: true,
            states: IndexMap::from([
                (0, "Disable LVR function"),
                (1, "Enable LVR function"),
            ]),
        }),
        ("OP_LVRLE", OptionInfo {
            byte_index: 1,
            bits_start: 5,
            bits_end: 6,
            editable: true,
            states: IndexMap::from([
                (0, "4.1V LVR Level 1"),
                (2, "3.7V LVR Level 2"),
                (1, "2.8V LVR Level 3"),
            ]),
        }),
        ("OP_SCM", OptionInfo {
            byte_index: 1,
            bits_start: 3,
            bits_end: 3,
            editable: true,
            states: IndexMap::from([
                (0, "SCM is invalid in warm up period"),
                (1, "SCM is valid in warm up period"),
            ]),
        }),
        ("OP_IO", OptionInfo {
            byte_index: 1,
            bits_start: 0,
            bits_end: 0,
            editable: true,
            states: IndexMap::from([
                (0, "IO is Input Only mode when reset occurs (Default)"),
                (1, "IO is Quasi-Bi mode when reset occurs"),
            ]),
        }),
        ("OP_ISP", OptionInfo {
            byte_index: 3,
            bits_start: 7,
            bits_end: 7,
            editable: true,
            states: IndexMap::from([
                (0, "Enable ISP function"),
                (1, "Disable ISP function"),
            ]),
        }),
        ("OP_ ISPPIN", OptionInfo {
            byte_index: 3,
            bits_start: 6,
            bits_end: 6,
            editable: true,
            states: IndexMap::from([
                (0, "Enter ISP mode only when P3.4 and P3.5 are connected to GND, simultaneously. (Default)"),
                (1, "Enter ISP mode directly regardless the condition of P3.4 and P3.5"),
            ]),
        }),
        ("OP_OSCDRV", OptionInfo {
            byte_index: 3,
            bits_start: 3,
            bits_end: 4,
            editable: true,
            states: IndexMap::from([
                (0, "Minimum"),
                (1, "Middle"),
                (2, "Maximum"),
            ]),
        }),
        ("OP_P3", OptionInfo {
            byte_index: 3,
            bits_start: 1,
            bits_end: 1,
            editable: true,
            states: IndexMap::from([
                (0, "P3 sink ability normal mode"),
                (1, "P3 sink ability large mode"),
            ]),
        }),
        ("OP_P1P4", OptionInfo {
            byte_index: 3,
            bits_start: 0,
            bits_end: 0,
            editable: true,
            states: IndexMap::from([
                (0, "P1/P4 dirver ability normal mode"),
                (1, "P1/P4 dirver ability large mode"),
            ]),
        }),
    ])
}
