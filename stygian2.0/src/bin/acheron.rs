use anyhow::{bail, Context, Result};
use rusqlite::Connection;
use serde::Serialize;
use stygian2::case::Case;
use std::{env, fs, path::PathBuf};

#[derive(Debug, Serialize)]
struct ManifestEntry {
    file_id: String,
    domain: String,
    relative_path: String,
    flags: i64,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("ACHERON ERROR: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let name = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: acheron <case_name>");
        std::process::exit(1);
    });

    let case = Case::new(name)?;
    case.open("acheron")?;

    print_header();
    case.log("ACHERON — Manifest reconstruction started", None)?;

    let backup_path = find_backup(&case)?;
    println!("✓ Backup located: {}", backup_path.display());

    let manifest_db = backup_path.join("Manifest.db");
    if !manifest_db.exists() {
        bail!("Manifest.db not found in backup");
    }

    let entries = read_manifest(&manifest_db)?;
    println!("✓ Indexed {} records", entries.len());

    let out_dir = case.evidence_path("acheron");
    fs::create_dir_all(&out_dir)?;

    let csv_path = out_dir.join("manifest.csv");
    let json_path = out_dir.join("manifest.json");

    export_csv(&entries, &csv_path)?;
    export_json(&entries, &json_path)?;

    case.log("ACHERON COMPLETE", None)?;
    println!("\n✓ ACHERON SUCCESS");
    println!("  CSV : {}", csv_path.display());
    println!("  JSON: {}", json_path.display());

    Ok(())
}

fn print_header() {
    println!(
        r#"
    ╔═══════════════════════════════════════════════════════════════════╗
    ║  █████╗  ██████╗██╗  ██╗███████╗██████╗  ██████╗ ███╗   ██╗      ║
    ║ ██╔══██╗██╔════╝██║ ██╔╝██╔════╝██╔══██╗██╔═══██╗████╗  ██║      ║
    ║ ███████║██║     █████╔╝ █████╗  ██████╔╝██║   ██║██╔██╗ ██║      ║
    ║ ██╔══██║██║     ██╔═██╗ ██╔══╝  ██╔══██╗██║   ██║██║╚██╗██║      ║
    ║ ██║  ██║╚██████╗██║  ██╗███████╗██║  ██║╚██████╔╝██║ ╚████║      ║
    ║ ╚═╝  ╚═╝ ╚═════╝╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═══╝      ║
    ║         RIVER OF RECONSTRUCTION - BACKUP MAPPING                  ║
    ╚═══════════════════════════════════════════════════════════════════╝
    "#
    );
}

fn find_backup(case: &Case) -> Result<PathBuf> {
    let search_paths = vec![
        case.backup_path(),
        PathBuf::from("./backups"),
        dirs::home_dir()
            .unwrap_or_default()
            .join(".local/share/idevicebackup"),
    ];

    for base in search_paths {
        if !base.exists() {
            continue;
        }

        if let Ok(entries) = fs::read_dir(&base) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && path.join("Manifest.db").exists() {
                    return Ok(path);
                }
            }
        }
    }

    bail!("No backup found. Run CHRONOS first.")
}

fn read_manifest(path: &PathBuf) -> Result<Vec<ManifestEntry>> {
    let conn = Connection::open(path)?;
    let mut stmt = conn.prepare(
        r#"
        SELECT fileID, domain, relativePath, flags
        FROM Files
        ORDER BY domain, relativePath
    "#,
    )?;

    let entries = stmt
        .query_map([], |row| {
            Ok(ManifestEntry {
                file_id: row.get(0)?,
                domain: row.get(1)?,
                relative_path: row.get(2)?,
                flags: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(entries)
}

fn export_csv(entries: &[ManifestEntry], path: &PathBuf) -> Result<()> {
    let mut wtr = csv::Writer::from_path(path)?;
    wtr.write_record(&["file_id", "domain", "relative_path", "flags"])?;
    for e in entries {
        wtr.write_record(&[&e.file_id, &e.domain, &e.relative_path, &e.flags.to_string()])?;
    }
    wtr.flush()?;
    Ok(())
}

fn export_json(entries: &[ManifestEntry], path: &PathBuf) -> Result<()> {
    let json = serde_json::to_string_pretty(entries)?;
    fs::write(path, json)?;
    Ok(())
}
