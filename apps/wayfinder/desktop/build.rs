#[allow(dead_code)]
#[path = "src/brand.rs"]
mod brand;

use std::{fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/brand.rs");
    println!("cargo:rerun-if-changed=assets/preview-icons.mask");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let directory = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let path = directory.join("wayfinder.ico");
    fs::write(&path, icon()).expect("write Wayfinder icon");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        // GNU windres passes RC paths to its preprocessor, so use local names for
        // inputs and outputs even when the workspace path contains spaces.
        fs::write(directory.join("wayfinder.rc"), "1 ICON \"wayfinder.ico\"\n")
            .expect("write Wayfinder resource script");
        let status = Command::new("windres")
            .current_dir(&directory)
            .args(["-i", "wayfinder.rc", "-O", "coff", "-o", "wayfinder-icon.o"])
            .status()
            .expect("start the GNU Windows resource compiler");
        assert!(status.success(), "compile the Wayfinder icon");
        println!(
            "cargo:rustc-link-arg-bin=wayfinder={}",
            directory.join("wayfinder-icon.o").display()
        );
        return;
    }
    winresource::WindowsResource::new()
        .set_icon(path.to_str().expect("Unicode icon path"))
        .set("FileDescription", "Wayfinder")
        .compile()
        .expect("embed Wayfinder icon in the Windows executable");
}

fn icon() -> Vec<u8> {
    let mut header = vec![0, 0, 1, 0, 3, 0];
    let mut images = Vec::new();
    for size in [16_u32, 32, 64] {
        let rgba = brand::logo(size);
        let mask_stride = size.div_ceil(32) * 4;
        let image_len = 40 + size * size * 4 + mask_stride * size;
        let offset = 6 + 3 * 16 + images.len() as u32;
        header.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        header.extend(image_len.to_le_bytes());
        header.extend(offset.to_le_bytes());
        let info = [40, size, size * 2, 0x0020_0001, 0, 0, 0, 0, 0, 0];
        for value in info {
            images.extend(value.to_le_bytes());
        }
        for y in (0..size).rev() {
            for x in 0..size {
                let i = ((y * size + x) * 4) as usize;
                images.extend([rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
            }
        }
        for y in (0..size).rev() {
            for byte in 0..mask_stride {
                let mut mask = 0;
                for bit in 0..8 {
                    let x = byte * 8 + bit;
                    if x < size && rgba[((y * size + x) * 4 + 3) as usize] == 0 {
                        mask |= 1 << (7 - bit);
                    }
                }
                images.push(mask);
            }
        }
    }
    header.extend(images);
    header
}
