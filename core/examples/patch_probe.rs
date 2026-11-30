/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Headless probe: tries the DA SLA patch against a DA file.
//!
//! Usage: cargo run -p penumbra-mtk --example patch_probe --features exploits -- <da.bin>

use anyhow::Result;
use hacc::TryRead;
use penumbra_mtk::hacc::Da;

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug")).init();

    let path = std::env::args().nth(1).expect("usage: patch_probe <da.bin>");
    let bytes = std::fs::read(path)?;
    let da = Da::try_read(&bytes)?;

    let mut entries: Vec<_> = da.entries().collect();
    println!("entries: {}", entries.len());

    let mut ok = 0usize;
    for (i, entry) in entries.iter_mut().enumerate() {
        println!("--- entry {i}: hw_code=0x{:X}", entry.hw_code());
        let head = entry.da1_data();
        println!("    da1_data len={} head={:?}", head.len(), &head[..head.len().min(80)]);
        match penumbra_mtk::da::xml::patch_da(entry) {
            Ok(()) => {
                ok += 1;
                println!("    patch_da2 ok");
            }
            Err(e) => println!("    patch_da2 failed: {e}"),
        }
    }

    println!("patched {ok} entries");
    Ok(())
}
