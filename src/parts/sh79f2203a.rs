// Auto-generated from GPT file for SH79F2203A

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("79f2203000"),
    chip_type: ChipType::Type7,
    custom_block: CustomBlock::Info1000,
    flash_size: 64512,
    eeprom_size: 1024,
    code_options: CodeOptions::Four {
        defaults: hex!("80000301"),
        mask: hex!("e0e8e002"),
    },
    jtag_id: 0x3213,
    sector_size: SectorSize::S512,
    security_level: SecurityLevel::Level4,
    bank_type: true,
    reset_pin: false,
    erase_delay: 0,
    frequency_division: 2,
    writer_capacity: 0xcd7ff,
    iap: false,
    isp_size: 0,
    chip_version: 1,
    part_num_address: None,
    customer_id: AddressField { address: 0x1000 },
    operation_number: AddressField { address: 0x1004 },
    customer_option: AddressField { address: 0x1006 },
    security: AddressField { address: 0x100a },
    serial_number: AddressField { address: 0x103c },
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
                states: IndexMap::from([(0, "Enable WDT function"), (1, "Disable WDT function")]),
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
                    (0, "Disable WDT function in the Power-Down mode"),
                    (1, "Enable WDT function in the Power-Down mode"),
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
                states: IndexMap::from([(0, "P1.3 used as RST pin"), (1, "P1.3 used as I/O pin")]),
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
            "OP_LVRLE",
            OptionInfo {
                byte_index: 1,
                bits_start: 5,
                bits_end: 6,
                editable: true,
                states: IndexMap::from([
                    (0, "4.1V LVR Level 1"),
                    (1, "3.7V LVR Level 2"),
                    (2, "2.8V LVR Level 3"),
                ]),
            },
        ),
        (
            "OP_SCM",
            OptionInfo {
                byte_index: 1,
                bits_start: 3,
                bits_end: 3,
                editable: true,
                states: IndexMap::from([
                    (0, "SCM is invalid in warm up period"),
                    (1, "SCM is valid in warm up period"),
                ]),
            },
        ),
        (
            "OP_PWMPIN",
            OptionInfo {
                byte_index: 2,
                bits_start: 5,
                bits_end: 7,
                editable: true,
                states: IndexMap::from([
                    (0, "The pin 20~25 as PWM0/PWM1/PWM2/PWM01/PWM11/PWM21"),
                    (1, "The pin 20~25 as PWM0/PWM01/PWM1/PWM11/PWM2/PWM21"),
                    (2, "The pin 20~25 as PWM21/PWM11/PWM01/PWM2/PWM1/PWM0"),
                    (3, "The pin 20~25 as PWM21/PWM2/PWM11/PWM1/PWM01/PWM0"),
                    (4, "The pin 20~25 as PWM2/PWM21/PWM11/PWM1/PWM01/PWM0"),
                ]),
            },
        ),
        (
            "OP_OSC",
            OptionInfo {
                byte_index: 2,
                bits_start: 0,
                bits_end: 3,
                editable: false,
                states: IndexMap::from([(0, "none"), (3, "\"0011b\" must be written")]),
            },
        ),
        (
            "OP_PWMDRV",
            OptionInfo {
                byte_index: 3,
                bits_start: 1,
                bits_end: 1,
                editable: true,
                states: IndexMap::from([(0, "Disable"), (1, "Enable")]),
            },
        ),
        (
            "OP_EUART1",
            OptionInfo {
                byte_index: 3,
                bits_start: 0,
                bits_end: 0,
                editable: false,
                states: IndexMap::from([(0, "TXD1 as P4.6"), (1, "TXD1 as P2.6")]),
            },
        ),
    ])
}
