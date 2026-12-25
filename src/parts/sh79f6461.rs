// Auto-generated from GPT file for SH79F6461

use super::{
    AddressField, ChipType, CodeOptions, CustomBlock, OptionInfo, Options, Part, SectorSize,
    SecurityLevel, SecurityRecordFormat, Voltage,
};
use hex_literal::hex;
use indexmap::IndexMap;

pub const PART: Part = Part {
    part_number: hex!("36f6002000"),
    chip_type: ChipType::Type2,
    custom_block: CustomBlock::Info1000,
    flash_size: 65536,
    eeprom_size: 2048,
    code_options: CodeOptions::Four {
        defaults: hex!("00000000"),
        mask: hex!("c00000f0"),
    },
    jtag_id: 0x3602,
    sector_size: SectorSize::S1024,
    security_level: SecurityLevel::Level3,
    bank_type: true,
    reset_pin: false,
    erase_delay: 0,
    frequency_division: 0,
    writer_capacity: 0x4d7ff,
    iap: true,
    isp_size: 1024,
    chip_version: 0,
    part_num_address: None,
    customer_id: AddressField { address: 0x1000 },
    operation_number: AddressField { address: 0x1004 },
    customer_option: AddressField { address: 0x1006 },
    security: AddressField { address: 0x100a },
    serial_number: AddressField { address: 0x103c },
    compatible_voltages: &[Voltage::V3_3],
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
                (0, "Disable WDT function(Default)"),
                (1, "Enable WDT function"),
            ]),
        }),
        ("OP_WDTPD", OptionInfo {
            byte_index: 0,
            bits_start: 6,
            bits_end: 6,
            editable: true,
            states: IndexMap::from([
                (0, "Disable WDT function in the Power-Down mode(Default)"),
                (1, "Enable WDT function in the Power-Down mode"),
            ]),
        }),
        ("OP_ISP", OptionInfo {
            byte_index: 3,
            bits_start: 7,
            bits_end: 7,
            editable: true,
            states: IndexMap::from([
                (0, "Enable ISP function (Default)"),
                (1, "Disable ISP function"),
            ]),
        }),
        ("OP_ISPPIN", OptionInfo {
            byte_index: 3,
            bits_start: 6,
            bits_end: 6,
            editable: true,
            states: IndexMap::from([
                (0, "Enter ISP mode only when P0.1 and  P0.2 are commected to GND simultaneously (Default)"),
                (1, "Enter ISP mode directly regardless the condition of P0.1 and P0.2"),
            ]),
        }),
        ("OP_OVL", OptionInfo {
            byte_index: 3,
            bits_start: 5,
            bits_end: 5,
            editable: true,
            states: IndexMap::from([
                (0, "OVL Generates WDT Reset (Default)"),
                (1, "OVL Generates OVL Interrupt"),
            ]),
        }),
        ("OP_CCEN", OptionInfo {
            byte_index: 3,
            bits_start: 4,
            bits_end: 4,
            editable: true,
            states: IndexMap::from([
                (0, "Disable CC function (Default)"),
                (1, "Enable CC function"),
            ]),
        }),
    ])
}
