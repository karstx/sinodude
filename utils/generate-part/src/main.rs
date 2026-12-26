use clap::Parser;
use std::collections::HashMap;
use std::fs;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum GptError {
    #[error("Invalid GPT header")]
    InvalidHeader,
    #[error("Invalid decrypted content")]
    InvalidContent,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error: {0}")]
    Parse(String),
}

/// Cipher key. `.0` is the ADD byte, `.1` is the constant XOR byte. The cipher
/// is `cipher[i] = ((plain[i] XOR const) + add) mod 256` per byte.
type KeyPair = (u8, u8);

/// Plain header literal. Some "alias" files prepend a metadata line (e.g.
/// `0031:SH32F9803.gpt:76D:...:`) before this magic — anything earlier in the
/// file is preserved verbatim.
const HEADER_MAGIC: &[u8] = b"[Version]\r\n3.00\r\n";

/// Plain prefixes the decrypted body may start with. The cipher's encrypted
/// body always begins with one of these — chip family decides which:
///   - `[Version]\r\n3.00\r\n` for the 32-bit Flash family (the magic is doubled inside the body as a self-check)
///   - `[ChipName]` for OTP / Grace-OTP / most Flash family
///   - `[ChipNumber]` for a small number of alias-prefixed files
const KNOWN_PREFIXES: &[&[u8]] = &[HEADER_MAGIC, b"[ChipName]", b"[ChipNumber]"];

/// Decrypt one byte with the cipher.
fn decrypt_byte(cipher: u8, keys: KeyPair) -> u8 {
    let num = cipher as u16 + if cipher < keys.0 { 256 } else { 0 };
    ((num - keys.0 as u16) as u8) ^ keys.1
}

/// Decrypt the encrypted body with known keys (no header processing).
fn decrypt_body(body: &[u8], keys: KeyPair) -> Vec<u8> {
    body.iter().map(|&c| decrypt_byte(c, keys)).collect()
}

/// All `(add, const)` pairs that decrypt the start of `body` to `target`. There
/// can be several at this short-length plaintext, so the caller scores them.
fn candidate_keys(body: &[u8], target: &[u8]) -> Vec<KeyPair> {
    let mut out = Vec::new();
    if body.len() < target.len() || target.is_empty() {
        return out;
    }
    // For each candidate `add`, `const` is fixed by position 0; verify positions 1..N.
    for add in 0u16..=255 {
        let add_b = add as u8;
        let const_b = decrypt_byte(body[0], (add_b, 0)) ^ target[0];
        let keys = (add_b, const_b);
        if body[1..target.len()]
            .iter()
            .zip(target[1..].iter())
            .all(|(&c, &p)| decrypt_byte(c, keys) == p)
        {
            out.push(keys);
        }
    }
    out
}

/// Find keys, strip any alias prefix, and decrypt. Returns
/// `(alias_prefix, keys, decrypted_body)`.
fn find_keys_and_decrypt(data: &[u8]) -> Result<(Vec<u8>, KeyPair, Vec<u8>), GptError> {
    let off = data
        .windows(HEADER_MAGIC.len())
        .position(|w| w == HEADER_MAGIC)
        .ok_or(GptError::InvalidHeader)?;
    let prefix = data[..off].to_vec();
    let body_start = off + HEADER_MAGIC.len();
    if body_start >= data.len() {
        return Err(GptError::InvalidContent);
    }
    let body = &data[body_start..];

    // Pick the (keys, plaintext) with the highest printable-byte count.
    let mut best: Option<(usize, KeyPair, Vec<u8>)> = None;
    for target in KNOWN_PREFIXES {
        for keys in candidate_keys(body, target) {
            let plain = decrypt_body(body, keys);
            let score = plain
                .iter()
                .filter(|&&b| (0x20..=0x7e).contains(&b) || b == 9 || b == 10 || b == 13)
                .count();
            if best.as_ref().is_none_or(|(s, _, _)| score > *s) {
                best = Some((score, keys, plain));
            }
        }
    }

    let (_, keys, plain) = best.ok_or(GptError::InvalidContent)?;
    Ok((prefix, keys, plain))
}

#[derive(Debug, Clone)]
pub struct AddressField {
    pub address: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Voltage {
    V3_3,
    V5_0,
}

#[derive(Debug, Clone)]
pub struct PartDefinition {
    pub chip_name: String,
    pub part_number: String,
    pub chip_type: u8,
    pub custom_block: u8,
    pub product_block: u8,
    pub flash_size: usize,
    pub jtag_id: u16,
    pub sector_size: usize,
    pub external_ram: usize,
    pub eeprom: usize,
    pub initial_option: u64,
    pub option_mask: u64,
    pub option_byte_count: usize,
    pub security_level: u8,
    pub bank_type: u8,
    pub reset_pin: u8,
    pub erase_delay: u8,
    pub frequency_division: u8,
    pub writer_capacity: u32,
    pub iap: u8,
    pub isp_size: u32,
    pub chip_version: u32,
    pub part_num_address: u32,
    pub customer_id: AddressField,
    pub operation_number: AddressField,
    pub customer_option: AddressField,
    pub security: AddressField,
    pub serial_number: AddressField,
    pub compatible_voltages: Vec<Voltage>,
    pub options: Vec<OptionDefinition>,
}

#[derive(Debug, Clone)]
pub struct OptionDefinition {
    pub name: String,
    pub byte_index: usize,
    pub bits_start: usize,
    pub bits_end: usize,
    pub items: Vec<(u8, String)>,
    pub editable: bool,
}

fn parse_gpt_content(content: &str) -> Result<PartDefinition, GptError> {
    let mut fields: HashMap<String, String> = HashMap::new();
    let mut options: Vec<OptionDefinition> = Vec::new();
    let mut in_options_section = false;
    let mut current_option: Option<OptionDefinition> = None;
    let mut current_items: Vec<(u8, String)> = Vec::new();

    for line in content.lines() {
        let line = line.trim();

        if line == "------ Options Begin ------" {
            in_options_section = true;
            continue;
        }
        if line == "------ Options End ------" {
            if let Some(mut opt) = current_option.take() {
                opt.items = std::mem::take(&mut current_items);
                options.push(opt);
            }
            in_options_section = false;
            continue;
        }

        if in_options_section {
            if line.starts_with("[OP_") && line.ends_with("]") {
                if let Some(mut opt) = current_option.take() {
                    opt.items = std::mem::take(&mut current_items);
                    options.push(opt);
                }
                let name = line[1..line.len() - 1].to_string();
                current_option = Some(OptionDefinition {
                    name,
                    byte_index: 0,
                    bits_start: 0,
                    bits_end: 0,
                    items: Vec::new(),
                    editable: false, // Will be set based on option_mask later
                });
                current_items.clear();
            } else if let Some(ref mut opt) = current_option {
                if line.starts_with("Byte ") {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 {
                        opt.byte_index = parts[1].parse().unwrap_or(0);
                    }
                } else if line.starts_with("Bits ") {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 3 {
                        opt.bits_start = parts[1].parse().unwrap_or(0);
                        opt.bits_end = parts[2].parse().unwrap_or(0);
                    }
                } else if line.starts_with("Items ") {
                    // Just the count, items follow
                } else if !line.is_empty() {
                    // Parse item line: "0	description"
                    let parts: Vec<&str> = line.splitn(2, '\t').collect();
                    if parts.len() == 2 {
                        if let Ok(value) = parts[0].parse::<u8>() {
                            current_items.push((value, parts[1].to_string()));
                        }
                    }
                }
            }
        } else if line.starts_with('[') && line.ends_with(']') {
            // Section header
        } else if !line.is_empty() && !line.starts_with('[') {
            // Value line - associate with the most recent section
        }
    }

    // Parse key-value pairs outside options section
    // Some fields have multiple lines (size + address), store as Vec
    let mut multi_fields: HashMap<String, Vec<String>> = HashMap::new();
    let mut current_key: Option<String> = None;
    for line in content.lines() {
        let line = line.trim();
        if line == "------ Options Begin ------" {
            break;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current_key = Some(line[1..line.len() - 1].to_string());
        } else if !line.is_empty() {
            if let Some(ref key) = current_key {
                // Single-value fields go to fields map (first value only)
                if !fields.contains_key(key) {
                    fields.insert(key.clone(), line.to_string());
                }
                // All values go to multi_fields
                multi_fields
                    .entry(key.clone())
                    .or_default()
                    .push(line.to_string());
            }
        }
    }

    // Helper to parse address fields (skip first value, just get the second value (address))
    let parse_address_field = |key: &str| -> AddressField {
        if let Some(values) = multi_fields.get(key) {
            if values.len() >= 2 {
                // values[0] is region (unused), values[1] is address
                let addr_str = values[1].trim_start_matches("0x").trim_start_matches("0X");
                if let Ok(address) = u32::from_str_radix(addr_str, 16) {
                    return AddressField { address };
                }
            }
        }
        AddressField { address: 0 }
    };

    let chip_name = fields
        .get("ChipName")
        .cloned()
        .ok_or_else(|| GptError::Parse("Missing ChipName".to_string()))?;

    let part_number = fields.get("PartNumber").cloned().unwrap_or_default();

    let chip_type = fields
        .get("ChipType")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let custom_block = fields
        .get("CustomBlock")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let product_block = fields
        .get("ProductBlock")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let flash_size = fields
        .get("FlashSize")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let jtag_id = fields
        .get("JTAG ID")
        .and_then(|s| u16::from_str_radix(s, 16).ok())
        .unwrap_or(0);

    let sector_size = fields
        .get("SectorSize")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let external_ram = fields
        .get("ExternalRAM")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let eeprom = fields
        .get("EEPROM")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let initial_option: u64 = fields
        .get("InitialOption")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let option_mask: u64 = fields
        .get("OptionMask")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let option_byte_count = fields
        .get("OptionByteCount")
        .and_then(|s| s.parse().ok())
        .unwrap_or(8);

    let security_level = fields
        .get("SecurityLevel")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let bank_type = fields
        .get("BankType")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    // Integer descriptor field: hex after "0x", otherwise a decimal rounded to the nearest integer.
    let int_field = |key: &str| -> u32 {
        fields
            .get(key)
            .and_then(
                |s| match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => s.parse::<f64>().ok().map(|v| v.round() as u32),
                },
            )
            .unwrap_or(0)
    };
    let reset_pin = int_field("RESETPIN") as u8;
    let erase_delay = int_field("EraseDelay") as u8;
    let frequency_division = int_field("Frequency_Division") as u8;
    let writer_capacity = int_field("WriterCapacity");
    let iap = int_field("IAP") as u8;
    let isp_size = int_field("ISPSIZE");
    let chip_version = int_field("ChipVersion");
    let part_num_address = int_field("PartNumAddress");

    // Parse VDD voltages (ignore 0.0)
    let mut compatible_voltages = Vec::new();
    for key in ["VDD0", "VDD1", "VDD2"] {
        if let Some(value) = fields.get(key) {
            if let Ok(v) = value.parse::<f32>() {
                match v {
                    v if (v - 3.3).abs() < 0.01 => {
                        if !compatible_voltages.contains(&Voltage::V3_3) {
                            compatible_voltages.push(Voltage::V3_3);
                        }
                    }
                    v if (v - 5.0).abs() < 0.01 => {
                        if !compatible_voltages.contains(&Voltage::V5_0) {
                            compatible_voltages.push(Voltage::V5_0);
                        }
                    }
                    _ => {} // Ignore 0.0 and any other values
                }
            }
        }
    }

    // Parse address fields
    let customer_id = parse_address_field("CustomerID");
    let operation_number = parse_address_field("OperationNumber");
    let customer_option = parse_address_field("CustomerOption");
    let security = parse_address_field("Security");
    let serial_number = parse_address_field("SerialNumber");

    // Determine editability of each option based on option_mask
    let option_mask_bytes = option_mask.to_le_bytes();
    for opt in &mut options {
        let bit_width = opt.bits_end - opt.bits_start + 1;
        let bits_mask = ((1u64 << bit_width) - 1) << opt.bits_start;
        let byte_mask = if opt.byte_index < 8 {
            option_mask_bytes[opt.byte_index] as u64
        } else {
            0
        };
        // Option is editable if all its bits are set in the mask
        opt.editable = (byte_mask & bits_mask) == bits_mask;
    }

    Ok(PartDefinition {
        chip_name,
        part_number,
        chip_type,
        custom_block,
        product_block,
        flash_size,
        jtag_id,
        sector_size,
        external_ram,
        eeprom,
        initial_option,
        option_mask,
        option_byte_count,
        security_level,
        bank_type,
        reset_pin,
        erase_delay,
        frequency_division,
        writer_capacity,
        iap,
        isp_size,
        chip_version,
        part_num_address,
        customer_id,
        operation_number,
        customer_option,
        security,
        serial_number,
        compatible_voltages,
        options,
    })
}

/// A definition with every field address at zero gives none.
fn has_customer_fields(part: &PartDefinition) -> bool {
    [
        &part.customer_id,
        &part.operation_number,
        &part.customer_option,
        &part.security,
        &part.serial_number,
    ]
    .iter()
    .any(|field| field.address != 0)
}

fn generate_rust_part_definition(part: &PartDefinition) -> String {
    let part_number_bytes = format_part_number(&part.part_number);
    let default_code_options = format_initial_options(part.initial_option, part.option_byte_count);
    let code_option_mask = format_initial_options(part.option_mask, part.option_byte_count);

    let mut output = String::new();

    output.push_str(&format!(
        "// Auto-generated from GPT file for {}\n\n",
        part.chip_name
    ));
    let mut imports = vec![
        "ChipType",
        "CodeOptions",
        "CustomBlock",
        "Options",
        "Part",
        "SectorSize",
        "SecurityLevel",
        "SecurityRecordFormat",
        "Voltage",
    ];
    if has_customer_fields(part) {
        imports.push("CustomerFields");
    }
    if !part.options.is_empty() {
        imports.push("OptionInfo");
    }
    imports.sort();
    output.push_str(&format!("use super::{{{}}};\n", imports.join(", ")));
    output.push_str("use hex_literal::hex;\n");
    output.push_str("use indexmap::IndexMap;\n\n");

    // Part constant
    output.push_str("pub const PART: Part = Part {\n");
    output.push_str(&format!(
        "    part_number: hex!(\"{}\"),\n",
        part_number_bytes
    ));
    output.push_str(&format!(
        "    chip_type: ChipType::{},\n",
        chip_type_variant(part.chip_type).unwrap()
    ));
    output.push_str(&format!(
        "    custom_block: CustomBlock::{},\n",
        custom_block_variant(part.custom_block).unwrap()
    ));
    output.push_str(&format!("    flash_size: {},\n", part.flash_size));
    output.push_str(&format!("    eeprom_size: {},\n", part.eeprom));
    output.push_str(&format!(
        "    code_options: CodeOptions::{} {{\n        defaults: hex!(\"{}\"),\n        mask: hex!(\"{}\"),\n    }},\n",
        code_options_variant(part.option_byte_count).unwrap(),
        default_code_options,
        code_option_mask
    ));
    output.push_str(&format!("    jtag_id: 0x{:04x},\n", part.jtag_id));
    output.push_str(&format!(
        "    sector_size: SectorSize::{},\n",
        sector_size_variant(part.sector_size).unwrap()
    ));
    output.push_str(&format!(
        "    security_level: SecurityLevel::{},\n",
        security_level_variant(part.security_level).unwrap()
    ));
    output.push_str(&format!("    bank_type: {},\n", part.bank_type != 0));
    output.push_str(&format!("    reset_pin: {},\n", part.reset_pin != 0));
    output.push_str(&format!("    erase_delay: {},\n", part.erase_delay));
    output.push_str(&format!(
        "    frequency_division: {},\n",
        part.frequency_division
    ));
    output.push_str(&format!(
        "    writer_capacity: 0x{:x},\n",
        part.writer_capacity
    ));
    output.push_str(&format!("    iap: {},\n", part.iap != 0));
    output.push_str(&format!("    isp_size: {},\n", part.isp_size));
    output.push_str(&format!("    chip_version: {},\n", part.chip_version));
    output.push_str(&match part.part_num_address {
        0 => "    part_num_address: None,\n".to_string(),
        addr => format!("    part_num_address: Some(0x{:x}),\n", addr),
    });

    // Address fields
    if has_customer_fields(part) {
        output.push_str(&format!(
            "    fields: Some(CustomerFields {{\n        customer_id: 0x{:04x},\n        operation_number: 0x{:04x},\n        customer_option: 0x{:04x},\n        security: 0x{:04x},\n        serial_number: 0x{:04x},\n    }}),\n",
            part.customer_id.address,
            part.operation_number.address,
            part.customer_option.address,
            part.security.address,
            part.serial_number.address
        ));
    } else {
        output.push_str("    fields: None,\n");
    }
    // Generate compatible_voltages
    let voltages_str: Vec<&str> = part
        .compatible_voltages
        .iter()
        .map(|v| match v {
            Voltage::V3_3 => "Voltage::V3_3",
            Voltage::V5_0 => "Voltage::V5_0",
        })
        .collect();
    output.push_str(&format!(
        "    compatible_voltages: &[{}],\n",
        voltages_str.join(", ")
    ));
    output.push_str("    options,\n");

    // A zero security address means the GPT defines no security region; every part
    // that has one uses the 0x19-byte Record19 layout.
    let security_record_format = if part.security.address == 0 {
        "SecurityRecordFormat::None"
    } else {
        "SecurityRecordFormat::Record19"
    };
    output.push_str(&format!(
        "    security_record_format: {},\n",
        security_record_format
    ));

    output.push_str("};\n\n");

    // Generate options function (always, even if empty)
    output.push_str("/// Get all code options metadata\n");
    output.push_str("pub fn options() -> Options {\n");
    if part.options.is_empty() {
        output.push_str("    IndexMap::new()\n");
    } else {
        output.push_str("    IndexMap::from([\n");
        for opt in &part.options {
            let name = opt.name.trim_end_matches(':');
            output.push_str(&format!("        (\"{}\", OptionInfo {{\n", name));
            output.push_str(&format!("            byte_index: {},\n", opt.byte_index));
            output.push_str(&format!("            bits_start: {},\n", opt.bits_start));
            output.push_str(&format!("            bits_end: {},\n", opt.bits_end));
            output.push_str(&format!("            editable: {},\n", opt.editable));
            output.push_str("            states: IndexMap::from([\n");
            for (value, desc) in &opt.items {
                let escaped_desc = desc.replace('\\', "\\\\").replace('"', "\\\"");
                output.push_str(&format!(
                    "                ({}, \"{}\"),\n",
                    value, escaped_desc
                ));
            }
            output.push_str("            ]),\n");
            output.push_str("        }),\n");
        }
        output.push_str("    ])\n");
    }
    output.push_str("}\n");

    output
}

fn format_part_number(part_number: &str) -> String {
    // Pad to 10 hex chars (5 bytes)
    let padded = format!("{:0<10}", part_number.to_lowercase());
    padded
}

fn format_initial_options(initial_option: u64, byte_count: usize) -> String {
    let bytes = initial_option.to_le_bytes();
    bytes
        .iter()
        .take(byte_count)
        .map(|b| format!("{:02x}", b))
        .collect()
}

#[derive(Parser)]
#[command(name = "generate-part")]
#[command(
    about = "Decrypt GPT files and generate part definitions for Sinowealth microcontrollers"
)]
struct Cli {
    /// GPT file(s) to process
    #[arg(required = true)]
    files: Vec<String>,

    /// Output directory for generated part definitions
    #[arg(short, long, default_value = "parts")]
    output_dir: String,

    /// Also write decrypted GPT files
    #[arg(short, long)]
    decrypt_only: bool,
}

fn chip_type_variant(chip_type: u8) -> Option<&'static str> {
    Some(match chip_type {
        0 => "Type0",
        2 => "Type2",
        4 => "Type4",
        7 => "Type7",
        _ => return None,
    })
}

fn custom_block_variant(custom_block: u8) -> Option<&'static str> {
    Some(match custom_block {
        0 => "Code",
        1 => "CodeEnd",
        2 => "Info0800",
        3 => "Info1000",
        4 => "Info2000",
        _ => return None,
    })
}

fn code_options_variant(option_byte_count: usize) -> Option<&'static str> {
    Some(match option_byte_count {
        4 => "Four",
        8 => "Eight",
        _ => return None,
    })
}

fn sector_size_variant(sector_size: usize) -> Option<&'static str> {
    Some(match sector_size {
        512 => "S512",
        1024 => "S1024",
        2048 => "S2048",
        _ => return None,
    })
}

fn security_level_variant(security_level: u8) -> Option<&'static str> {
    Some(match security_level {
        0 => "Level0",
        1 => "Level1",
        2 => "Level2",
        3 => "Level3",
        4 => "Level4",
        5 => "Level5",
        _ => return None,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Create output directory
    if !cli.decrypt_only {
        fs::create_dir_all(&cli.output_dir)?;
    }

    for file_path in &cli.files {
        println!("Processing: {}", file_path);

        // Read, recover keys, decrypt
        let file_content = fs::read(file_path)?;
        let (alias_prefix, keys, decrypted_body) = find_keys_and_decrypt(&file_content)?;
        println!("  Keys: ({:#04x}, {:#04x})", keys.0, keys.1);

        let content = String::from_utf8_lossy(&decrypted_body);
        let part = parse_gpt_content(&content)?; // parse already to verify that it was correctly decrypted

        println!("  Chip: {}", part.chip_name);

        // Write decrypted file: preserve any alias-prefix bytes and the plain header.
        let mut decrypted_output = alias_prefix;
        decrypted_output.extend_from_slice(HEADER_MAGIC);
        decrypted_output.extend_from_slice(&decrypted_body);
        let decrypted_path = format!("{}.decrypted", file_path);
        fs::write(&decrypted_path, &decrypted_output)?;
        println!("  Decrypted: {}", decrypted_path);

        if cli.decrypt_only {
            continue;
        }

        // sinodude has no variant for what it cannot program: the vendor's Andes and 32-bit parts
        // (security levels above 5) and chip types 1 and 6, which the vendor's own tool removes
        // from its list.
        if part.bank_type > 1 || part.reset_pin > 1 || part.iap > 1 {
            println!("  Skipped: a flag field is neither 0 nor 1");
            continue;
        }
        if code_options_variant(part.option_byte_count).is_none()
            || sector_size_variant(part.sector_size).is_none()
        {
            println!(
                "  Skipped: unsupported option byte count {} or sector size {}",
                part.option_byte_count, part.sector_size
            );
            continue;
        }
        if chip_type_variant(part.chip_type).is_none()
            || custom_block_variant(part.custom_block).is_none()
            || security_level_variant(part.security_level).is_none()
        {
            println!(
                "  Skipped: unsupported chip type {}, custom block {} or security level {}",
                part.chip_type, part.custom_block, part.security_level
            );
            continue;
        }

        // Generate part definition
        let rust_code = generate_rust_part_definition(&part);
        let output_filename = format!(
            "{}/{}.rs",
            cli.output_dir,
            part.chip_name.to_lowercase().replace("-", "_")
        );
        fs::write(&output_filename, &rust_code)?;
        println!("  Generated: {}", output_filename);
    }

    println!("\nDone!");
    Ok(())
}
