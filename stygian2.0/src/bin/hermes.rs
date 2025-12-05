use anyhow::{bail, Context, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use stygian2::case::Case;
use std::collections::HashMap;
use std::{env, fs, path::PathBuf};

#[derive(Debug, Serialize, Deserialize, Clone)]
struct CallRecord {
    date: String,
    timestamp: i64,
    duration: i64,
    call_type: String,
    phone_number: String,
    answered: bool,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("HERMES ERROR: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let name = env::args().nth(1).context("Usage: hermes <case_name>")?;
    let case = Case::new(name)?;
    case.open("hermes")?;

    println!(
        r#"
    ╔═══════════════════════════════════════════════════════════════════╗
    ║ ██╗  ██╗███████╗██████╗ ███╗   ███╗███████╗███████╗             ║
    ║ ██║  ██║██╔════╝██╔══██╗████╗ ████║██╔════╝██╔════╝             ║
    ║ ███████║█████╗  ██████╔╝██╔████╔██║█████╗  ███████╗             ║
    ║ ██╔══██║██╔══╝  ██╔══██╗██║╚██╔╝██║██╔══╝  ╚════██║             ║
    ║ ██║  ██║███████╗██║  ██║██║ ╚═╝ ██║███████╗███████║             ║
    ║ ╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝╚═╝     ╚═╝╚══════╝╚══════╝             ║
    ║            MESSENGER GOD - CALL HISTORY EXTRACTOR                ║
    ╚═══════════════════════════════════════════════════════════════════╝
    "#
    );

    case.log("HERMES — Extracting Call History", None)?;

    let backup_path = find_backup(&case)?;
    println!("✓ Found backup: {}", backup_path.display());

    let call_db_path = find_call_db(&backup_path)?;
    println!("✓ Located call history database");

    let calls = extract_calls(&call_db_path)?;
    println!("✓ Extracted {} call records", calls.len());

    let grouped = group_by_phone(&calls);

    let evidence_dir = case.evidence_path("calls");
    fs::create_dir_all(&evidence_dir)?;

    for (phone, records) in grouped {
        let sanitized = sanitize_phone(&phone);

        let csv_path = evidence_dir.join(format!("call_history_{}.csv", sanitized));
        let json_path = evidence_dir.join(format!("call_history_{}.json", sanitized));

        export_calls(&records, &csv_path, &json_path)?;

        println!("✓ Exported {} calls for {}", records.len(), phone);
    }

    println!("\n✓ HERMES SUCCESS");
    println!("  Output: {}", evidence_dir.display());

    case.log(&format!("HERMES COMPLETE — {} total calls", calls.len()), None)?;

    Ok(())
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

fn find_call_db(backup_path: &PathBuf) -> Result<PathBuf> {
    let manifest_db = backup_path.join("Manifest.db");
    let conn = Connection::open(manifest_db)?;

    let mut stmt = conn.prepare(
        "SELECT fileID FROM Files WHERE relativePath = 'Library/CallHistoryDB/CallHistory.storedata'",
    )?;

    let file_id: String = stmt
        .query_row([], |row| row.get(0))
        .context("CallHistory.storedata not found")?;

    let prefix = &file_id[0..2];
    let call_path = backup_path.join(prefix).join(&file_id);

    if !call_path.exists() {
        bail!("Call history database not found");
    }

    Ok(call_path)
}

fn extract_calls(call_db: &PathBuf) -> Result<Vec<CallRecord>> {
    let conn = Connection::open(call_db)?;

    let mut stmt = conn.prepare(
        r#"
    SELECT 
        ZDATE,
        ZDURATION,
        ZCALLTYPE,
        ZADDRESS,
        ZANSWERED
    FROM ZCALLRECORD
    ORDER BY ZDATE DESC
"#,
    )?;

    let calls = stmt
        .query_map([], |row| {
            let date_apple: f64 = row.get(0).unwrap_or(0.0);
            let timestamp = (date_apple as i64) + 978307200;
            let dt = chrono::DateTime::<chrono::Utc>::from_timestamp(timestamp, 0).unwrap_or_default();

            let duration: i64 = row.get(1).unwrap_or(0);
            let call_type: i32 = row.get(2).unwrap_or(0);
            let phone: Option<String> = row.get(3).ok();
            let answered: i32 = row.get(4).unwrap_or(0);

            let call_type_str = match call_type {
                1 => "Incoming",
                2 => "Outgoing",
                4 => "Missed",
                _ => "Unknown",
            };

            Ok(CallRecord {
                date: dt.format("%Y-%m-%d %H:%M:%S").to_string(),
                timestamp,
                duration,
                call_type: call_type_str.to_string(),
                phone_number: phone.unwrap_or_else(|| "Unknown".to_string()),
                answered: answered == 1,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(calls)
}

fn group_by_phone(calls: &[CallRecord]) -> HashMap<String, Vec<CallRecord>> {
    let mut groups: HashMap<String, Vec<CallRecord>> = HashMap::new();
    for call in calls {
        groups
            .entry(call.phone_number.clone())
            .or_insert_with(Vec::new)
            .push(call.clone());
    }

    groups
}

fn sanitize_phone(phone: &str) -> String {
    let digits: String = phone.chars().filter(|c| c.is_numeric()).collect();
    if digits.is_empty() {
        return "UNKNOWN".to_string();
    }

    if digits.len() >= 10 {
        let len = digits.len();
        let area = &digits[len - 10..len - 7];
        let prefix = &digits[len - 7..len - 4];
        let line = &digits[len - 4..];
        format!("+1-{}-{}-{}", area, prefix, line)
    } else {
        digits
    }
}

fn export_calls(calls: &[CallRecord], csv_path: &PathBuf, json_path: &PathBuf) -> Result<()> {
    let mut wtr = csv::Writer::from_path(csv_path)?;
    wtr.write_record(&["Date", "Timestamp", "Duration", "Type", "Phone", "Answered"])?;

    for call in calls {
        wtr.write_record(&[
            &call.date,
            &call.timestamp.to_string(),
            &call.duration.to_string(),
            &call.call_type,
            &call.phone_number,
            &call.answered.to_string(),
        ])?;
    }
    wtr.flush()?;

    let json = serde_json::to_string_pretty(calls)?;
    fs::write(json_path, json)?;

    Ok(())
}
