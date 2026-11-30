use anyhow::Result;
use hacc::TryRead;
use penumbra_mtk::exploit::DaEntryExt;
use penumbra_mtk::hacc::Da;

fn main() -> Result<()> {
    let path = std::env::args().nth(1).unwrap();
    let bytes = std::fs::read(&path)?;
    let da = Da::try_read(&bytes)?;
    let entries: Vec<_> = da.entries().collect();
    println!("entries: {}", entries.len());
    for e in &entries {
        println!(
            "hw=0x{:X} sub=0x{:X} hw_ver=0x{:X} sw_ver=0x{:X} ver={:?} arch={:?}",
            e.hw_code(), e.hw_sub_code(), e.hw_ver(), e.sw_ver(), e.version(), e.arch()
        );
        println!("  hash_offset={:?} hash_type={:?}", e.hash_offset(), e.get_hash_type());
    }
    Ok(())
}
