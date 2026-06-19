use diffscan::comparison::compare_folders;
use diffscan::config::ScannerConfig;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== DiffScan Folder Comparison Example ===");

    let old_dir = Path::new("src");
    let new_dir = Path::new("src"); // comparing src with itself for demonstration

    if !old_dir.exists() {
        println!("Target directory 'src' does not exist. Skipping comparison.");
        return Ok(());
    }

    println!("Comparing folder layout of '{:?}' with itself...", old_dir);
    let config = ScannerConfig::default();

    // Perform folder comparison
    let res = compare_folders(old_dir, new_dir, config, None)?;

    println!("Results:");
    println!("  Unchanged files count: {}", res.unchanged.len());
    println!("  Added files count:     {}", res.added.len());
    println!("  Removed files count:   {}", res.removed.len());
    println!("  Modified files count:  {}", res.modified.len());

    Ok(())
}
