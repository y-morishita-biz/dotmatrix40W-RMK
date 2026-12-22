use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::{env, fs};

use const_gen::*;
use xz2::stream::{LzmaOptions, Stream};
use xz2::write::XzEncoder;

fn main() {
    println!("cargo:rerun-if-changed=vial.json");
    println!("cargo:rerun-if-env-changed=KEYBOARD_TOML_PATH");
    println!("cargo:rerun-if-env-changed=LINKER_MEMORY_X_PATH");

    let keyboard_toml_path =
        env::var("KEYBOARD_TOML_PATH").unwrap_or_else(|_| "keyboard.toml".to_owned());
    let linker_memory_x_path =
        env::var("LINKER_MEMORY_X_PATH").unwrap_or_else(|_| "memory.x".to_owned());

    println!("cargo:rerun-if-changed={keyboard_toml_path}");
    println!("cargo:rerun-if-changed={linker_memory_x_path}");

    check_storage_bounds(&keyboard_toml_path);
    generate_vial_config();

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR should be set by cargo"));
    File::create(out_dir.join("memory.x"))
        .expect("failed to create copied memory.x")
        .write_all(
            &fs::read(&linker_memory_x_path).expect("failed to read selected linker memory file"),
        )
        .expect("failed to copy memory.x");

    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rustc-link-arg=--nmagic");
    println!("cargo:rustc-link-arg=-Tlink.x");
    println!("cargo:rustc-link-arg=-Tdefmt.x");
}

/// Guard against the storage region overlapping the bootloader.
///
/// The dotmatrix40W ships with the nice!60 no-SD UF2 bootloader (and the
/// Adafruit/Raytac S140 variant) located at 0x000F4000-0x00100000. Storage is
/// configured at 0x000F0000 with a sector size of 4 KiB; if num_sectors goes
/// above 4 the wipe-once `clear_storage = true` boot will erase the start of
/// the bootloader and break double-tap-reset DFU. This check fails the build
/// before we ship a UF2 that bricks the bootloader.
fn check_storage_bounds(keyboard_toml_path: &str) {
    const BOOTLOADER_START: u64 = 0x000F4000;
    const SECTOR_SIZE: u64 = 4096;

    let toml = match fs::read_to_string(keyboard_toml_path) {
        Ok(s) => s,
        Err(_) => return,
    };

    let mut start_addr: Option<u64> = None;
    let mut num_sectors: Option<u64> = None;
    let mut in_storage = false;

    for line in toml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_storage = trimmed == "[storage]";
            continue;
        }
        if !in_storage {
            continue;
        }
        let stripped = match trimmed.split_once('#') {
            Some((before, _)) => before.trim(),
            None => trimmed,
        };
        if let Some((key, value)) = stripped.split_once('=') {
            let key = key.trim();
            let value = value.trim();
            if key == "start_addr" {
                start_addr = parse_u64(value);
            } else if key == "num_sectors" {
                num_sectors = parse_u64(value);
            }
        }
    }

    if let (Some(start), Some(sectors)) = (start_addr, num_sectors) {
        let end = start + sectors * SECTOR_SIZE;
        if end > BOOTLOADER_START {
            panic!(
                "[storage] start_addr (0x{:08X}) + num_sectors ({}) * 4 KiB = 0x{:08X} \
                 overlaps the bootloader region (starts at 0x{:08X}). \
                 Reduce num_sectors so end <= 0x{:08X}, or the wipe-once boot will \
                 erase the bootloader and brick double-tap-reset DFU.",
                start, sectors, end, BOOTLOADER_START, BOOTLOADER_START
            );
        }
    }
}

fn parse_u64(value: &str) -> Option<u64> {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix("0x").or_else(|| value.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()
    } else {
        value.parse::<u64>().ok()
    }
}

fn generate_vial_config() {
    let out_file = Path::new(&env::var_os("OUT_DIR").expect("OUT_DIR should be set by cargo"))
        .join("config_generated.rs");

    let mut content = String::new();
    File::open("vial.json")
        .expect("failed to open vial.json")
        .read_to_string(&mut content)
        .expect("failed to read vial.json");

    let minified_json = json::stringify(json::parse(&content).expect("failed to parse vial.json"));
    // Vial GUI v0.7.4 / v0.7.5 (the officially distributed .app/.exe) calls
    // `lzma.decompress(payload)` with default arguments, which uses
    // FORMAT_AUTO. In practice that bundled Python runtime does not reliably
    // decode the .xz stream that `Stream::new_easy_encoder` produces, while it
    // accepts the legacy lzma-alone container produced by `new_lzma_encoder`.
    // Stick with lzma-alone (dict_size = 64 KiB) to remain compatible with the
    // installed Vial GUI base; this also matches the long-running format
    // documented in README.md.
    let mut options = LzmaOptions::new_preset(6).expect("failed to create lzma options");
    options.dict_size(1 << 16);
    let stream = Stream::new_lzma_encoder(&options).expect("failed to create lzma encoder");
    let mut encoder = XzEncoder::new_stream(Vec::new(), stream);
    encoder
        .write_all(minified_json.as_bytes())
        .expect("failed to compress vial.json");
    let keyboard_def_compressed = encoder.finish().expect("failed to finalize lzma config");

    let keyboard_id: Vec<u8> = vec![0xF6, 0x4C, 0x2B, 0x3C, 0x40, 0x40, 0x00, 0x01];
    let generated = [
        const_declaration!(pub VIAL_KEYBOARD_DEF = keyboard_def_compressed),
        const_declaration!(pub VIAL_KEYBOARD_ID = keyboard_id),
    ]
    .map(|s| "#[allow(clippy::redundant_static_lifetimes)]\n".to_owned() + s.as_str())
    .join("\n");

    fs::write(out_file, generated).expect("failed to write config_generated.rs");
}
