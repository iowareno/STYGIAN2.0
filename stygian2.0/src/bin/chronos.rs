use anyhow::{Context, Result};
use std::env;
use std::fs;
use std::process::Command;
use stygian2::case::Case;

fn main() {
    if let Err(e) = run() {
        eprintln!("CHRONOS ERROR: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let name = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: chronos <case_name>");
        std::process::exit(1);
    });

    let case = Case::new(name)?;
    case.open("chronos")?;

    println!(r#"
    ╔═══════════════════════════════════════════════════════════════════╗
    ║  ██████╗██╗  ██╗██████╗  ██████╗ ███╗   ██╗ ██████╗ ███████╗     ║
    ║ ██╔════╝██║  ██║██╔══██╗██╔═══██╗████╗  ██║██╔═══██╗██╔════╝     ║
    ║ ██║     ███████║██████╔╝██║   ██║██╔██╗ ██║██║   ██║███████╗     ║
    ║ ██║     ██╔══██║██╔══██╗██║   ██║██║╚██╗██║██║   ██║╚════██║     ║
    ║ ╚██████╗██║  ██║██║  ██║╚██████╔╝██║ ╚████║╚██████╔╝███████║     ║
    ║  ╚═════╝╚═╝  ╚═╝╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═══╝ ╚═════╝ ╚══════╝     ║
    ║                TITAN OF TIME - BACKUP CREATOR                     ║
    ╚═══════════════════════════════════════════════════════════════════╝
    "#);

    case.log("CHRONOS — Full Backup Starting", None)?;

    let dir = case.backup_path();
    fs::create_dir_all(&dir)?;

    println!("📱 Starting iPhone backup...");
    println!("⏳ This may take 5-30 minutes\n");

    let status = Command::new("idevicebackup2")
        .args(["backup", "--unencrypted", dir.to_str().unwrap()])
        .status()
        .context("idevicebackup2 failed")?;

    if status.success() && dir.join("Manifest.plist").exists() {
        println!("\n✓ CHRONOS SUCCESS");
        println!("  Location: {}", dir.display());
        case.log("CHRONOS COMPLETE", None)?;
    } else {
        println!("\n❌ CHRONOS FAILED");
        case.log("CHRONOS FAILED", None)?;
    }

    Ok(())
}
