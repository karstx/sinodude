#[allow(dead_code)]
#[path = "../src/ihex.rs"]
mod ihex;
#[allow(dead_code)]
#[path = "../src/parts/mod.rs"]
mod parts;

use parts::{Part, SecurityLevel, SecurityRecordFormat, SspInhibit, PARTS};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const PROBE_PART: &str = "sh68f90a";
const PASSWORD: &str = "a1b2c3d4e5f6";
const WRONG_PASSWORD: &str = "0f1e2d3c4b5a";

struct Output {
    ok: bool,
    text: String,
}

#[derive(Clone)]
struct Snapshot {
    flash: Vec<u8>,
    eeprom: Option<Vec<u8>>,
    customer_id: Option<String>,
    operation_number: Option<String>,
    serial_number: Option<String>,
    code_options: Option<String>,
    security: Option<String>,
}

struct Bench {
    programmer: String,
    port: Option<String>,
    part_name: &'static str,
    part: &'static Part,
    dir: PathBuf,
}

impl Bench {
    fn args(&self, sub: &str, part: &str) -> Vec<String> {
        let mut args = vec![
            sub.to_string(),
            "-c".into(),
            self.programmer.clone(),
            "-p".into(),
            part.to_string(),
        ];
        if let Some(port) = &self.port {
            args.push("--port".into());
            args.push(port.clone());
        }
        if let Ok(power) = env::var("SINODUDE_TEST_POWER") {
            args.push("--power".into());
            args.push(power);
        }
        if env::var("SINODUDE_TEST_USE_RESET_PIN").is_ok_and(|v| v == "1") {
            args.push("--use_reset_pin".into());
        }
        args
    }

    fn run_as(&self, part: &str, sub: &str, extra: &[&str]) -> Output {
        let mut args = self.args(sub, part);
        args.extend(extra.iter().map(|s| s.to_string()));
        let out = Command::new(env!("CARGO_BIN_EXE_sinodude"))
            .args(&args)
            .output()
            .expect("failed to start sinodude");
        let text = format!(
            "$ sinodude {}\n{}{}",
            args.join(" "),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        Output {
            ok: out.status.success(),
            text,
        }
    }

    fn run(&self, sub: &str, extra: &[&str]) -> Output {
        self.run_as(self.part_name, sub, extra)
    }

    fn must(&self, sub: &str, extra: &[&str]) -> Result<Output, String> {
        let out = self.run(sub, extra);
        if out.ok {
            Ok(out)
        } else {
            Err(format!("command failed:\n{}", tail(&out.text, 12)))
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn hex_file(&self, name: &str, data: &[u8]) -> String {
        let path = self.path(name);
        fs::write(&path, ihex::to_ihex(data.to_vec()).unwrap()).unwrap();
        path.to_string_lossy().into_owned()
    }

    fn load_hex(&self, path: &Path, size: usize) -> Vec<u8> {
        let mut data = ihex::from_ihex(&fs::read_to_string(path).unwrap(), size).unwrap();
        data.resize(size, 0);
        data
    }

    fn read(&self, extra: &[&str]) -> Result<Snapshot, String> {
        let flash_path = self.path("read-flash.hex");
        let eeprom_path = self.path("read-eeprom.hex");
        let _ = fs::remove_file(&flash_path);
        let _ = fs::remove_file(&eeprom_path);
        let mut args = vec!["--flash", flash_path.to_str().unwrap()];
        if self.part.eeprom_size > 0 {
            args.extend(["--eeprom", eeprom_path.to_str().unwrap()]);
        }
        args.extend_from_slice(extra);
        let out = self.must("read", &args)?;
        Ok(Snapshot {
            flash: self.load_hex(&flash_path, self.part.flash_size),
            eeprom: (self.part.eeprom_size > 0)
                .then(|| self.load_hex(&eeprom_path, self.part.eeprom_size)),
            customer_id: field(&out.text, "Customer ID: "),
            operation_number: field(&out.text, "Operation Number: "),
            serial_number: field(&out.text, "Serial Number: "),
            code_options: field(&out.text, "Code Options: "),
            security: field(&out.text, "Security: "),
        })
    }

    fn write_flash(&self, data: &[u8], extra: &[&str]) -> Output {
        let file = self.hex_file("write-flash.hex", data);
        let mut args = vec!["--flash", file.as_str()];
        args.extend_from_slice(extra);
        self.run("write", &args)
    }

    fn must_write(&self, data: &[u8], extra: &[&str]) -> Result<Output, String> {
        let out = self.write_flash(data, extra);
        if out.ok {
            Ok(out)
        } else {
            Err(format!("write failed:\n{}", tail(&out.text, 12)))
        }
    }

    fn protection_supported(&self) -> bool {
        self.part.security_record_format == SecurityRecordFormat::Record19
            && !self.part.protection_exceeds_record()
    }

    fn restore(&self, backup: &Snapshot) -> Result<(), String> {
        let file = self.hex_file("backup-flash.hex", &backup.flash);
        let mut args = vec!["--flash", file.as_str(), "--ignore_part_number"];
        for (flag, value) in [
            ("--customer_option", &backup.code_options),
            ("--customer_id", &backup.customer_id),
            ("--operation_number", &backup.operation_number),
            ("--serial_number", &backup.serial_number),
        ] {
            if let Some(v) = value {
                args.extend([flag, v.as_str()]);
            }
        }
        let eeprom_file;
        if let Some(eeprom) = &backup.eeprom {
            eeprom_file = self.hex_file("backup-eeprom.hex", eeprom);
            args.extend(["--eeprom", eeprom_file.as_str()]);
        }
        if !self.run("write", &args).ok {
            args.extend(["--key", PASSWORD]);
            self.must("write", &args)?;
        }
        let now = self.read(&[])?;
        expect(
            now.flash == backup.flash,
            "restored flash differs from the backup",
        )?;
        expect(
            now.eeprom == backup.eeprom,
            "restored EEPROM differs from the backup",
        )?;
        expect(
            now.code_options == backup.code_options,
            "restored code options differ from the backup",
        )
    }
}

fn field(text: &str, prefix: &str) -> Option<String> {
    text.lines()
        .find_map(|l| l.trim().strip_prefix(prefix))
        .map(|v| v.trim().to_string())
}

fn tail(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(n);
    let mut head = lines
        .first()
        .map(|l| format!("{}\n", l))
        .unwrap_or_default();
    if start > 1 {
        head.push_str("...\n");
    }
    head + &lines[start.max(1)..].join("\n")
}

fn expect(cond: bool, msg: &str) -> Result<(), String> {
    if cond {
        Ok(())
    } else {
        Err(msg.to_string())
    }
}

fn pattern(len: usize, seed: u64) -> Vec<u8> {
    let mut x = seed | 1;
    let mut data: Vec<u8> = (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 24) as u8
        })
        .collect();
    // SJMP $ at the reset vector keeps the target idle if it ever boots this image.
    data[0] = 0x80;
    data[1] = 0xfe;
    data
}

fn uniform(data: &[u8]) -> Option<u8> {
    let first = *data.first()?;
    data.iter().all(|&b| b == first).then_some(first)
}

fn same(a: &[u8], b: &[u8], range: std::ops::Range<usize>) -> bool {
    a[range.clone()] == b[range]
}

fn hex_arg(v: usize) -> String {
    format!("{:#x}", v)
}

fn hex_bytes(hex: &str) -> Vec<u8> {
    (0..hex.len() / 2)
        .filter_map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
        .collect()
}

fn detect(bench: &mut Bench) -> Result<(), String> {
    if let Ok(name) = env::var("SINODUDE_TEST_PART") {
        let (key, part) = PARTS
            .entries()
            .find(|(k, _)| **k == name)
            .ok_or_else(|| format!("unknown part {}", name))?;
        bench.part_name = *key;
        bench.part = part;
        return Ok(());
    }

    let mut probe: &'static str = PROBE_PART;
    for _ in 0..3 {
        let out = bench.run_as(probe, "security", &["--ignore_part_number"]);
        if let Some(number) = field(&out.text, "Target Part Number: ") {
            let mut found: Vec<(&'static str, &'static Part)> = PARTS
                .entries()
                .filter(|(_, p)| parts::hex_string(&p.part_number) == number)
                .map(|(k, p)| (*k, *p))
                .collect();
            found.sort_by_key(|(k, _)| *k);
            return match found.as_slice() {
                [(name, part)] => {
                    bench.part_name = name;
                    bench.part = part;
                    Ok(())
                }
                [] => Err(format!("no known part has part number {}", number)),
                many => Err(format!(
                    "part number {} matches {}; set SINODUDE_TEST_PART",
                    number,
                    many.iter().map(|(k, _)| *k).collect::<Vec<_>>().join(", ")
                )),
            };
        }
        let id = field(&out.text, "Target MCU ID: ")
            .and_then(|s| u16::from_str_radix(&s, 16).ok())
            .ok_or_else(|| format!("could not talk to the target:\n{}", tail(&out.text, 8)))?;
        let mut same_id: Vec<&'static str> = PARTS
            .entries()
            .filter(|(_, p)| p.jtag_id == id && !p.options_in_flash())
            .map(|(k, _)| *k)
            .collect();
        same_id.sort();
        probe = same_id
            .first()
            .copied()
            .ok_or_else(|| format!("no known part has JTAG ID {:04x}", id))?;
    }
    Err("could not identify the connected part".into())
}

struct Suite<'a> {
    bench: &'a Bench,
    blank: u8,
    code_size: usize,
    failures: Vec<String>,
}

impl<'a> Suite<'a> {
    fn image(&self, seed: u64) -> Vec<u8> {
        let mut data = pattern(self.code_size, seed);
        data.resize(self.bench.part.flash_size, self.blank);
        data
    }

    fn check(&mut self, name: &str, f: impl FnOnce(&Bench, u8) -> Result<(), String>) {
        let start = Instant::now();
        let result = f(self.bench, self.blank);
        let secs = start.elapsed().as_secs_f32();
        match result {
            Ok(()) => println!("PASS  {} ({:.1}s)", name, secs),
            Err(e) => {
                println!(
                    "FAIL  {} ({:.1}s)\n      {}",
                    name,
                    secs,
                    e.replace('\n', "\n      ")
                );
                self.failures.push(name.to_string());
            }
        }
    }
}

struct Restore<'a> {
    bench: &'a Bench,
    backup: Snapshot,
}

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        match self.bench.restore(&self.backup) {
            Ok(()) => println!("chip restored from backup"),
            Err(e) => {
                println!(
                    "RESTORE FAILED: {}\nthe original image is in {}",
                    e,
                    self.bench.path("backup-flash.hex").display()
                );
                if !std::thread::panicking() {
                    panic!("the chip was not restored: {}", e);
                }
            }
        }
    }
}

#[test]
#[ignore = "needs a programmer and a target; set SINODUDE_TEST_PORT and pass --ignored"]
fn hardware() {
    let programmer =
        env::var("SINODUDE_TEST_PROGRAMMER").unwrap_or_else(|_| "sinodude-serial".into());
    let port = env::var("SINODUDE_TEST_PORT").ok();
    if programmer == "sinodude-serial" && port.is_none() {
        panic!("set SINODUDE_TEST_PORT to the programmer's serial port");
    }
    let dir = env::temp_dir().join(format!("sinodude-hw-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();

    let mut bench = Bench {
        programmer,
        port,
        part_name: PROBE_PART,
        part: PARTS.get(PROBE_PART).unwrap(),
        dir,
    };
    detect(&mut bench).unwrap_or_else(|e| panic!("{}", e));
    let bench = bench;
    let part = bench.part;
    assert!(
        part.flash_size <= 0x10000,
        "parts over 64 KiB are not supported by this test"
    );
    println!(
        "target: {} ({} KiB flash, {} B sectors, {} B EEPROM), files in {}",
        bench.part_name,
        part.flash_size / 1024,
        part.sector_size.bytes(),
        part.eeprom_size,
        bench.dir.display()
    );

    let backup = bench
        .read(&[])
        .unwrap_or_else(|e| panic!("backup read failed: {}", e));
    let again = bench
        .read(&[])
        .unwrap_or_else(|e| panic!("second read failed: {}", e));
    assert!(
        backup.flash == again.flash && backup.eeprom == again.eeprom,
        "two reads of the untouched chip differ; fix the connection first"
    );
    let protected = backup
        .security
        .as_deref()
        .is_some_and(|s| !s.starts_with("unprotected"));
    if protected {
        let security = backup.security.clone().unwrap_or_default();
        assert!(
            env::var("SINODUDE_TEST_ALLOW_PROTECTED").is_ok_and(|v| v == "1"),
            "the chip is protected ({}); protected groups cannot be backed up and would be lost. \
             Set SINODUDE_TEST_ALLOW_PROTECTED=1 to run anyway",
            security
        );
        println!(
            "WARNING: the chip is protected ({}); protected groups will be restored blank",
            security
        );
    }
    bench.hex_file("backup-flash.hex", &backup.flash);
    if let Some(eeprom) = &backup.eeprom {
        bench.hex_file("backup-eeprom.hex", eeprom);
    }
    let fields = format!(
        "code options: {}\ncustomer id: {}\noperation number: {}\nserial number: {}\n",
        backup.code_options.as_deref().unwrap_or("-"),
        backup.customer_id.as_deref().unwrap_or("-"),
        backup.operation_number.as_deref().unwrap_or("-"),
        backup.serial_number.as_deref().unwrap_or("-"),
    );
    fs::write(bench.path("backup-fields.txt"), &fields).unwrap();
    print!("backup:\n{}", fields);
    let _restore = Restore {
        bench: &bench,
        backup: backup.clone(),
    };

    bench
        .must("erase", &[])
        .unwrap_or_else(|e| panic!("mass erase failed: {}", e));
    let erased = bench.read(&[]).unwrap_or_else(|e| panic!("{}", e));
    let blank = uniform(&erased.flash).unwrap_or_else(|| {
        panic!("flash is not uniform after a mass erase; the erase did not complete")
    });
    println!(
        "PASS  mass erase leaves uniform flash (blank byte {:#04x})",
        blank
    );

    let options = backup
        .code_options
        .as_deref()
        .map(hex_bytes)
        .unwrap_or_default();
    let code_size = part.flash_layout(&options).code_end;
    if code_size < part.flash_size {
        println!(
            "      flash from {:#x} up is reserved for the data EEPROM; test images leave it blank",
            code_size
        );
    }
    let mut suite = Suite {
        bench: &bench,
        blank,
        code_size,
        failures: vec![],
    };
    core_checks(&mut suite);
    layout_checks(&mut suite);
    boot_rom_checks(&mut suite);
    if part.eeprom_size > 0 {
        eeprom_checks(&mut suite);
    }
    if env::var("SINODUDE_TEST_PROTECTION").is_ok_and(|v| v == "1") {
        if bench.protection_supported() {
            protection_checks(&mut suite);
        } else {
            println!("SKIP  protection: not supported for {}", bench.part_name);
        }
    } else {
        println!("SKIP  protection: set SINODUDE_TEST_PROTECTION=1 to run");
    }

    let failures = suite.failures.clone();
    drop(_restore);
    assert!(failures.is_empty(), "failed: {}", failures.join(", "));
}

fn core_checks(s: &mut Suite) {
    let size = s.code_size;
    let sector = s.bench.part.sector_size.bytes();
    let a = s.image(0x5eed_0001);
    let b = s.image(0x5eed_0002);

    s.check("full write and read back", |bench, _| {
        bench.must_write(&a, &[])?;
        expect(
            bench.read(&[])?.flash == a,
            "read back differs from the written image",
        )
    });

    s.check("full overwrite of a programmed chip", |bench, _| {
        bench.must_write(&b, &[])?;
        expect(
            bench.read(&[])?.flash == b,
            "read back differs from the second image",
        )
    });

    s.check("mass erase of a programmed chip", |bench, blank| {
        bench.must("erase", &[])?;
        expect(
            uniform(&bench.read(&[])?.flash) == Some(blank),
            "flash is not blank after mass erase",
        )
    });

    let mid = (size / 2) / sector * sector;
    s.check("sector erase in the middle", |bench, blank| {
        bench.must_write(&a, &[])?;
        bench.must(
            "erase",
            &[
                "--start_addr",
                &hex_arg(mid),
                "--end_addr",
                &hex_arg(mid + sector),
            ],
        )?;
        let got = bench.read(&[])?.flash;
        expect(
            uniform(&got[mid..mid + sector]) == Some(blank),
            "sector not blank",
        )?;
        expect(
            same(&got, &a, 0..mid) && same(&got, &a, mid + sector..size),
            "data outside the sector changed",
        )
    });

    s.check(
        "sector erase of the last sector (start only)",
        |bench, blank| {
            bench.must("erase", &["--start_addr", &hex_arg(size - sector)])?;
            let got = bench.read(&[])?.flash;
            expect(
                uniform(&got[size - sector..]) == Some(blank),
                "last sector not blank",
            )?;
            expect(
                same(&got, &a, 0..mid),
                "data before the erased sectors changed",
            )
        },
    );

    s.check("partial write into one sector", |bench, _| {
        bench.must_write(
            &b,
            &[
                "--start_addr",
                &hex_arg(mid),
                "--end_addr",
                &hex_arg(mid + sector),
            ],
        )?;
        let got = bench.read(&[])?.flash;
        expect(same(&got, &b, mid..mid + sector), "written sector differs")?;
        expect(same(&got, &a, 0..mid), "data before the sector changed")
    });

    s.check("partial write with only a start address", |bench, _| {
        let start = size - 2 * sector;
        bench.must_write(&b, &["--start_addr", &hex_arg(start)])?;
        let got = bench.read(&[])?.flash;
        expect(same(&got, &b, start..size), "written range differs")?;
        expect(same(&got, &a, 0..mid), "data before the range changed")
    });

    s.check("partial write with only an end address", |bench, _| {
        bench.must_write(&b, &["--end_addr", &hex_arg(sector)])?;
        let got = bench.read(&[])?.flash;
        expect(same(&got, &b, 0..sector), "written range differs")?;
        expect(same(&got, &a, sector..mid), "data after the range changed")
    });

    s.check(
        "misaligned address is rejected without touching the chip",
        |bench, _| {
            let before = bench.read(&[])?.flash;
            let out = bench.run("erase", &["--start_addr", &hex_arg(sector + 1)]);
            expect(
                !out.ok && out.text.contains("not aligned"),
                "misaligned erase was accepted",
            )?;
            expect(bench.read(&[])?.flash == before, "flash changed")
        },
    );

    s.check(
        "customer ID, operation number and serial number",
        |bench, _| {
            bench.must_write(
                &a,
                &[
                    "--customer_id",
                    "11223344",
                    "--operation_number",
                    "5566",
                    "--serial_number",
                    "99aabbcc",
                ],
            )?;
            let got = bench.read(&[])?;
            expect(got.flash == a, "flash differs")?;
            expect(
                got.customer_id.as_deref() == Some("11223344"),
                "customer ID differs",
            )?;
            expect(
                got.operation_number.as_deref() == Some("5566"),
                "operation number differs",
            )?;
            expect(
                got.serial_number.as_deref() == Some("99aabbcc"),
                "serial number differs",
            )
        },
    );

    s.check("custom fields survive a full rewrite", |bench, _| {
        bench.must_write(&b, &[])?;
        let got = bench.read(&[])?;
        expect(got.flash == b, "flash differs")?;
        expect(
            got.customer_id.as_deref() == Some("11223344"),
            "customer ID lost",
        )?;
        expect(
            got.serial_number.as_deref() == Some("99aabbcc"),
            "serial number lost",
        )
    });

    s.check("code option write", |bench, _| {
        let current = bench
            .read(&[])?
            .code_options
            .ok_or("the tool did not report code options")?;
        let Some(changed) = flip_safe_option(bench.part, &current) else {
            println!("      no LVR level option on this part; rewriting the current value");
            bench.must_write(&a, &["--customer_option", &current])?;
            return expect(
                bench.read(&[])?.code_options.as_deref() == Some(current.as_str()),
                "code options changed",
            );
        };
        bench.must_write(&a, &["--customer_option", &changed])?;
        let got = bench.read(&[])?;
        expect(
            got.code_options.as_deref() == Some(changed.as_str()),
            "options not applied",
        )?;
        expect(got.flash == a, "flash differs")?;
        bench.must_write(&a, &["--customer_option", &current])?;
        expect(
            bench.read(&[])?.code_options.as_deref() == Some(current.as_str()),
            "could not put the original options back",
        )
    });
}

fn flip_safe_option(part: &Part, current: &str) -> Option<String> {
    let mut bytes = hex_bytes(current);
    let options = (part.options)();
    let (_, info) = options
        .iter()
        .find(|(name, info)| name.contains("LVRLEVEL") && info.editable)?;
    let width = info.bits_end - info.bits_start + 1;
    let mask = ((1u16 << width) - 1) as u8;
    let byte = bytes.get_mut(info.byte_index)?;
    let value = (*byte >> info.bits_start) & mask;
    let next = *info.states.keys().find(|&&k| k != value)?;
    *byte = (*byte & !(mask << info.bits_start)) | (next << info.bits_start);
    Some(parts::hex_string(&bytes))
}

fn layout_checks(s: &mut Suite) {
    let part = s.bench.part;
    let size = part.flash_size;
    let a = s.image(0x5eed_0007);
    let full = pattern(size, 0x5eed_0008);

    if s.code_size < size {
        s.check(
            "data in the EEPROM area of flash is refused before the erase",
            |bench, _| {
                bench.must_write(&a, &[])?;
                let out = bench.write_flash(&full, &[]);
                expect(
                    !out.ok && out.text.contains("reserved for the data EEPROM"),
                    "an image with data in the EEPROM area was accepted",
                )?;
                expect(
                    bench.read(&[])?.flash == a,
                    "the refused write changed flash",
                )
            },
        );
    }

    let Some(current) = s
        .bench
        .read(&[])
        .ok()
        .and_then(|snapshot| snapshot.code_options)
    else {
        return;
    };
    let mut options = hex_bytes(&current);
    if options.len() < 8 {
        return;
    }
    let fixed = (4..8).find_map(|i| {
        let bits = !part.code_options.mask()[i];
        (bits != 0).then(|| (i, 1u8 << bits.trailing_zeros()))
    });
    if let Some((byte, bit)) = fixed {
        let mut changed = options.clone();
        changed[byte] ^= bit;
        let changed = parts::hex_string(&changed);
        s.check(
            "code options that change fixed bits are refused before the erase",
            |bench, _| {
                bench.must_write(&a, &[])?;
                let out = bench.write_flash(&a, &["--customer_option", &changed]);
                expect(
                    !out.ok && out.text.contains("fixes"),
                    "options changing fixed bits were accepted",
                )?;
                let got = bench.read(&[])?;
                expect(got.flash == a, "the refused write changed flash")?;
                expect(
                    got.code_options.as_deref() == Some(current.as_str()),
                    "the refused write changed the code options",
                )
            },
        );
    }

    options[7] = (options[7] & 0x0f) | 0x70;
    if part.flash_layout(&options).boot_start == size {
        return;
    }
    let with_boot = parts::hex_string(&options);

    s.check(
        "code options that reserve a boot area are refused",
        |bench, _| {
            bench.must_write(&a, &[])?;
            let out = bench.write_flash(&a, &["--customer_option", &with_boot]);
            expect(
                !out.ok && out.text.contains("boot (ISP) area"),
                "options reserving a boot area were accepted",
            )?;
            let got = bench.read(&[])?;
            expect(got.flash == a, "the refused write changed flash")?;
            expect(
                got.code_options.as_deref() == Some(current.as_str()),
                "the refused write changed the code options",
            )
        },
    );
}

fn boot_rom_checks(s: &mut Suite) {
    let part = s.bench.part;
    let a = s.image(0x5eed_000c);

    let Some(boot) = part.boot_rom() else {
        s.check(
            "--boot_rom is refused on a part without a boot ROM",
            |bench, _| {
                bench.must_write(&a, &[])?;
                let boot_file = bench.hex_file("boot-rom.hex", &[0]);
                let out = bench.write_flash(&a, &["--boot_rom", &boot_file]);
                expect(
                    !out.ok && out.text.contains("has no boot ROM"),
                    "--boot_rom was accepted",
                )?;
                expect(
                    bench.read(&[])?.flash == a,
                    "the refused write changed flash",
                )
            },
        );
        return;
    };
    let boot = boot.start as usize..boot.end as usize;
    if boot.end > part.flash_size {
        return;
    }
    let full = pattern(part.flash_size, 0x5eed_000d);
    let mut boot_image = vec![0; boot.start];
    boot_image.extend(pattern(boot.len(), 0x5eed_000e));
    let boot_file = s.bench.hex_file("boot-rom.hex", &boot_image);

    s.check(
        "--boot_rom writes the boot ROM and the whole code flash",
        |bench, _| {
            let out = bench.write_flash(&full, &["--boot_rom", &boot_file]);
            expect(out.ok, &format!("write failed:\n{}", tail(&out.text, 12)))?;
            expect(
                out.text.contains("boot ROM"),
                "the write did not report a boot ROM write",
            )?;
            expect(
                bench.read(&[])?.flash == full,
                "read back differs from the written image",
            )?;
            expect(
                bench
                    .must("security", &[])?
                    .text
                    .contains("Boot ROM: unlocked"),
                "the boot ROM is not reported unlocked",
            )
        },
    );

    s.check(
        "--boot_rom_lock locks the boot ROM and a later --boot_rom write replaces it",
        |bench, _| {
            let out = bench.write_flash(&full, &["--boot_rom", &boot_file, "--boot_rom_lock"]);
            expect(out.ok, &format!("write failed:\n{}", tail(&out.text, 12)))?;
            expect(
                bench
                    .must("security", &[])?
                    .text
                    .contains("Boot ROM: locked"),
                "the boot ROM is not reported locked",
            )?;
            bench.must_write(&full, &[])?;
            expect(
                bench
                    .must("security", &[])?
                    .text
                    .contains("Boot ROM: locked"),
                "a plain write changed the boot ROM lock",
            )?;
            bench.must_write(&full, &["--boot_rom", &boot_file])?;
            expect(
                bench
                    .must("security", &[])?
                    .text
                    .contains("Boot ROM: unlocked"),
                "the boot ROM is still locked after a new --boot_rom write",
            )
        },
    );
}

fn eeprom_checks(s: &mut Suite) {
    let size = s.bench.part.eeprom_size;
    let flash = s.image(0x5eed_0003);
    let data = pattern(size, 0x5eed_0004);

    s.check("EEPROM write and read back", |bench, _| {
        bench.must_write(&flash, &[])?;
        let file = bench.hex_file("write-eeprom.hex", &data);
        bench.must("write", &["--eeprom", &file])?;
        let got = bench.read(&[])?;
        expect(
            got.eeprom.as_deref() == Some(data.as_slice()),
            "EEPROM differs",
        )?;
        expect(got.flash == flash, "flash changed by an EEPROM write")
    });

    s.check("EEPROM erase", |bench, _| {
        bench.must("erase", &["--eeprom"])?;
        let got = bench.read(&[])?;
        let eeprom = got.eeprom.ok_or("no EEPROM read")?;
        expect(uniform(&eeprom).is_some(), "EEPROM not uniform after erase")?;
        expect(got.flash == flash, "flash changed by an EEPROM erase")
    });
}

fn protection_checks(s: &mut Suite) {
    let part = s.bench.part;
    let size = s.code_size;
    let group_size = part.protect_group_size();
    let groups = part.protect_group_count().min(size.div_ceil(group_size));
    let g = 1.min(groups - 1);
    let other = groups - 1;
    let protected = g * group_size..((g + 1) * group_size).min(size);
    let unprotected = other * group_size..((other + 1) * group_size).min(size);
    let a = s.image(0x5eed_0005);
    let b = s.image(0x5eed_0006);
    let sector = part.sector_size.bytes();

    let unlocked_with = |bench: &Bench, blank: u8, extra: &[&str]| -> Result<(), String> {
        bench.must("erase", extra)?;
        let got = bench.read(&[])?;
        expect(
            got.security
                .as_deref()
                .is_some_and(|s| s.starts_with("unprotected")),
            "still protected after mass erase",
        )?;
        expect(
            uniform(&got.flash) == Some(blank),
            "flash not blank after mass erase",
        )
    };
    let unlocked = |bench: &Bench, blank: u8| unlocked_with(bench, blank, &[]);

    if part.boot_rom().is_some() && s.bench.programmer == "sinodude-serial" {
        s.check(
            "clearing protection does not use the erase that clears the boot ROM",
            |bench, blank| {
                bench.must_write(&a, &[])?;
                bench.must(
                    "security",
                    &["--read_protect", "all", "--write_protect", "all"],
                )?;
                let out = bench.must("erase", &[])?;
                expect(!out.text.contains("mode 2"), "the mass erase used mode 2")?;
                unlocked(bench, blank)
            },
        );
    }

    s.check(
        &format!("read protection on group {}", g),
        |bench, blank| {
            bench.must_write(&a, &[])?;
            bench.must("security", &["--read_protect", &g.to_string()])?;
            let got = bench.read(&[])?.flash;
            expect(
                !same(&got, &a, protected.clone()),
                "protected group is still readable",
            )?;
            expect(
                same(&got, &a, unprotected.clone()),
                "an unprotected group is unreadable",
            )?;
            unlocked(bench, blank)
        },
    );

    s.check(
        &format!("write protection on group {}", g),
        |bench, blank| {
            bench.must_write(&a, &[])?;
            let group = g.to_string();
            let mut args = vec!["--write_protect", group.as_str(), "--ultra_security"];
            match bench.part.ssp_inhibit() {
                SspInhibit::Flag => args.push("--ssp_inhibit"),
                SspInhibit::PerGroup => args.extend(["--ssp_inhibit", group.as_str()]),
                SspInhibit::None => {}
            }
            bench.must("security", &args)?;
            let report = bench.run("security", &[]);
            let listed =
                report.text.contains(&format!("group {} ", g)) && report.text.contains("write");
            let hidden = !report.ok && report.text.contains("hides its identity");
            expect(
                listed || hidden,
                "security neither lists the write-protected group nor reports a hidden identity",
            )?;
            let got = bench.read(&[]).map(|s| s.flash);
            expect(
                got.as_ref().map_or(true, |f| *f != a),
                "flash still reads back after write protection",
            )?;
            let start = unprotected.start;
            let out = bench.write_flash(
                &b,
                &[
                    "--start_addr",
                    &hex_arg(start),
                    "--end_addr",
                    &hex_arg(start + sector),
                ],
            );
            if bench.part.security_level == SecurityLevel::Level4 {
                expect(
                    !out.ok,
                    "programming was accepted on a write-protected part",
                )?;
            }
            unlocked(bench, blank)
        },
    );

    let ssp_inhibit = s.bench.part.ssp_inhibit();
    let group = g.to_string();
    let mut flags = vec![(
        "ultra security",
        vec!["--ultra_security"],
        "Ultra security: on".to_string(),
    )];
    match ssp_inhibit {
        SspInhibit::Flag => flags.push((
            "SSP inhibit",
            vec!["--ssp_inhibit"],
            "SSP inhibit: on".to_string(),
        )),
        SspInhibit::PerGroup => flags.push((
            "SSP inhibit on one group",
            vec!["--ssp_inhibit", group.as_str()],
            format!("group {} ", g),
        )),
        SspInhibit::None => s.check(
            "--ssp_inhibit is refused on a part without it",
            |bench, _| {
                let out = bench.run("security", &["--ssp_inhibit"]);
                expect(
                    !out.ok && out.text.contains("has no SSP inhibit setting"),
                    "--ssp_inhibit was accepted",
                )
            },
        ),
    }
    for (name, args, shown) in flags {
        s.check(
            &format!("{} is set alone and cleared by a mass erase", name),
            |bench, blank| {
                bench.must_write(&a, &[])?;
                bench.must("security", &args)?;
                let report = bench.run("security", &[]);
                let listed = report.ok && report.text.contains(&shown);
                let hidden = !report.ok && report.text.contains("hides its identity");
                let result = expect(
                    listed || hidden,
                    "security neither shows the setting nor reports a hidden identity",
                );
                unlocked(bench, blank)?;
                result?;
                let report = bench.must("security", &[])?;
                expect(
                    report.text.contains("Ultra security: off")
                        && report.text.contains("(unprotected)")
                        && !report.text.contains("SSP inhibit: on"),
                    "the setting survived a mass erase",
                )
            },
        );
    }

    s.check(
        "partial write outside a read-protected group",
        |bench, blank| {
            bench.must_write(&a, &[])?;
            bench.must("security", &["--read_protect", &g.to_string()])?;
            let start = unprotected.start;
            let range = [
                "--start_addr",
                &hex_arg(start),
                "--end_addr",
                &hex_arg(start + sector),
            ];
            let out = bench.write_flash(&b, &range);
            let got = bench.read(&[])?.flash;
            let kept = same(&got, &a, start..start + sector);
            let written = same(&got, &b, start..start + sector);
            expect(
                written || kept,
                "the sector was erased but not rewritten: data lost",
            )?;
            expect(out.ok && written, "the write did not complete")?;
            expect(
                same(&got, &a, 0..protected.start) && same(&got, &a, protected.end..start),
                "data outside the written sector changed",
            )?;
            let after = bench.read(&[])?;
            expect(
                after
                    .security
                    .as_deref()
                    .is_some_and(|s| !s.starts_with("unprotected")),
                "the partial write dropped the protection",
            )?;
            unlocked(bench, blank)
        },
    );

    if !s.bench.part.security_level.has_password() {
        s.check(
            "a part without a password refuses --password",
            |bench, _| {
                let out = bench.run("security", &["--password", PASSWORD]);
                expect(
                    !out.ok && out.text.contains("has no customer password"),
                    "--password was accepted",
                )
            },
        );
        return;
    }

    s.check(
        "a password locks the part until the right key",
        |bench, blank| {
            bench.must_write(&a, &[])?;
            bench.must("security", &["--password", PASSWORD])?;
            let plain = bench.run("security", &[]);
            expect(
                !plain.ok && plain.text.contains("hides its identity"),
                "the part answered without a key",
            )?;
            let wrong = bench.run("security", &["--key", WRONG_PASSWORD]);
            expect(
                !wrong.ok && wrong.text.contains("Unlock key rejected"),
                "a wrong key was not rejected",
            )?;
            let right = bench.read(&["--key", PASSWORD])?;
            expect(
                right.flash == a,
                "flash does not read back with the right key",
            )?;
            let erase = bench.run("erase", &[]);
            expect(
                !erase.ok && erase.text.contains("password-protected"),
                "a mass erase without the password was not refused",
            )?;
            unlocked_with(bench, blank, &["--key", PASSWORD])
        },
    );

    s.check(
        "mass erase with the password recovers a fully locked chip",
        |bench, blank| {
            bench.must_write(&a, &[])?;
            bench.must(
                "security",
                &[
                    "--read_protect",
                    "all",
                    "--write_protect",
                    "all",
                    "--password",
                    PASSWORD,
                ],
            )?;
            unlocked_with(bench, blank, &["--key", PASSWORD])
        },
    );
}
