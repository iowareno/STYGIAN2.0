use anyhow::{anyhow, bail, Context, Result};
use chrono::{DateTime, Local, Utc};
use rusqlite::Connection;
use serde::Serialize;
use stygian2::case::Case;
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Clone)]
struct Note {
    id: i64,
    title: String,
    body: String,
    folder: String,
    created: Option<DateTime<Local>>,
    modified: Option<DateTime<Local>>,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("OBOLUS ERROR: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let name = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: obolus <case_name>");
        std::process::exit(1);
    });

    let case = Case::new(name)?;
    case.open("obolus")?;

    print_header();
    case.log("OBOLUS — Extracting Notes", None)?;

    let backup = find_backup(&case)?;
    println!("✓ Backup located: {}", backup.display());

    let notes_db = find_notes_db(&backup)?;
    println!("✓ Notes DB: {}", notes_db.display());

    let conn = Connection::open(&notes_db)?;
    let notes = load_notes(&conn)?;
    println!("✓ Extracted {} notes", notes.len());

    if notes.is_empty() {
        println!("⚠️  No notes found");
        return Ok(());
    }

    let out_dir = case.evidence_path("notes");
    fs::create_dir_all(&out_dir)?;

    let csv_path = out_dir.join("notes.csv");
    let json_path = out_dir.join("notes.json");
    let md_dir = out_dir.join("markdown");

    export_csv(&notes, &csv_path)?;
    export_json(&notes, &json_path)?;
    export_markdown(&notes, &md_dir)?;

    case.log("OBOLUS COMPLETE", None)?;
    println!("\n✓ OBOLUS SUCCESS");
    println!("  CSV : {}", csv_path.display());
    println!("  JSON: {}", json_path.display());
    println!("  MD  : {}", md_dir.display());

    Ok(())
}

fn print_header() {
    println!(
        r#"
    ╔═══════════════════════════════════════════════════════════════════╗
    ║  ██████╗ ██████╗  ██████╗ ██╗     ██╗   ██╗██╗███████╗           ║
    ║ ██╔════╝██╔═══██╗██╔═══██╗██║     ██║   ██║██║██╔════╝           ║
    ║ ██║     ██║   ██║██║   ██║██║     ██║   ██║██║███████╗           ║
    ║ ██║     ██║   ██║██║   ██║██║     ██║   ██║██║╚════██║           ║
    ║ ╚██████╗╚██████╔╝╚██████╔╝███████╗╚██████╔╝██║███████║           ║
    ║  ╚═════╝ ╚═════╝  ╚═════╝ ╚══════╝ ╚═════╝ ╚═╝╚══════╝           ║
    ║                     KEEPER OF NOTES                              ║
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

fn find_notes_db(backup_root: &PathBuf) -> Result<PathBuf> {
    let manifest_path = backup_root.join("Manifest.db");
    if !manifest_path.exists() {
        return Err(anyhow!("Manifest.db not found in backup folder."));
    }

    let conn = Connection::open(&manifest_path)?;

    let mut stmt = conn.prepare(
        r#"
        SELECT fileID, relativePath
        FROM Files
        WHERE
            domain LIKE '%com.apple.notes%'
            AND lower(relativePath) LIKE '%notestore%'
        LIMIT 1
    "#,
    )?;

    let mut rows = stmt.query([])?;
    let row = rows
        .next()?
        .ok_or_else(|| anyhow!("Notes database not found in Manifest.db"))?;

    let file_id: String = row.get(0)?;

    let hash_prefix = file_id.get(0..2).unwrap_or("");
    let candidate = backup_root.join(hash_prefix).join(&file_id);
    let notes_path = if candidate.exists() {
        candidate
    } else {
        backup_root.join(&file_id)
    };

    if !notes_path.exists() {
        return Err(anyhow!(
            "Notes DB file {} not found in backup folder.",
            file_id
        ));
    }

    Ok(notes_path)
}

fn load_notes(conn: &Connection) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        r#"
        SELECT
            Z_PK,
            COALESCE(ZTITLE, ''),
            COALESCE(ZSNIPPET, ''),
            ZFOLDER,
            ZCREATIONDATE,
            ZMODIFICATIONDATE,
            COALESCE(ZDISPLAYTEXT, '')
        FROM ZICCLOUDSYNCINGOBJECT
        WHERE
            (ZTITLE IS NOT NULL AND ZTITLE != '')
            OR (ZSNIPPET IS NOT NULL AND ZSNIPPET != '')
            OR (ZDISPLAYTEXT IS NOT NULL AND ZDISPLAYTEXT != '')
        ORDER BY ZMODIFICATIONDATE DESC
    "#,
    )?;

    let mut rows = stmt.query([])?;
    let mut output = Vec::new();

    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let title: String = row.get(1)?;
        let snippet: String = row.get(2)?;
        let folder_id: Option<i64> = row.get(3)?;
        let created_ts: Option<f64> = row.get(4)?;
        let modified_ts: Option<f64> = row.get(5)?;
        let display_text: String = row.get(6)?;

        let body = if !display_text.is_empty() {
            display_text
        } else {
            snippet
        };

        output.push(Note {
            id,
            title,
            body,
            folder: folder_id
                .map(|f| f.to_string())
                .unwrap_or_else(|| "unknown".to_string()),
            created: apple_time_to_datetime(created_ts),
            modified: apple_time_to_datetime(modified_ts),
        });
    }

    Ok(output)
}

fn apple_time_to_datetime(ts: Option<f64>) -> Option<DateTime<Local>> {
    ts.and_then(|val| {
        let apple_epoch = 978307200.0; // seconds between 1970 and 2001
        let unix_ts = val + apple_epoch;
        let utc = DateTime::<Utc>::from_timestamp(unix_ts as i64, 0)?;
        Some(utc.with_timezone(&Local))
    })
}

fn export_json(notes: &[Note], out_path: &PathBuf) -> Result<()> {
    let data = serde_json::to_string_pretty(notes)?;
    fs::write(out_path, data)?;
    Ok(())
}

fn export_csv(notes: &[Note], out_path: &PathBuf) -> Result<()> {
    let mut wtr = csv::Writer::from_path(out_path)?;

    wtr.write_record(&["id", "title", "body", "folder", "created", "modified"])?;

    for n in notes {
        wtr.write_record(&[
            n.id.to_string(),
            n.title.clone(),
            n.body.replace('\n', " "),
            n.folder.clone(),
            n.created.map(|d| d.to_string()).unwrap_or_default(),
            n.modified.map(|d| d.to_string()).unwrap_or_default(),
        ])?;
    }

    wtr.flush()?;
    Ok(())
}

fn export_markdown(notes: &[Note], out_dir: &PathBuf) -> Result<()> {
    fs::create_dir_all(out_dir)?;

    for n in notes {
        let safe_title = safe_filename(&n.title);
        let filename = out_dir.join(format!("{}_{}.md", n.id, safe_title));

        let mut file = fs::File::create(&filename)?;

        use std::io::Write;
        writeln!(file, "# {}", n.title)?;
        writeln!(
            file,
            "**Created:** {}\n**Modified:** {}\n",
            n.created.map(|d| d.to_string()).unwrap_or_default(),
            n.modified.map(|d| d.to_string()).unwrap_or_default()
        )?;
        writeln!(file, "Folder: {}\n", n.folder)?;
        writeln!(file, "{}", n.body)?;
    }

    Ok(())
}

fn safe_filename(input: &str) -> String {
    let bad_chars = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
    let mut output = input.to_string();

    for c in bad_chars {
        output = output.replace(c, "_");
    }

    output
}
