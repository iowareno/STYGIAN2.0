use anyhow::{bail, Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use stygian2::case::Case;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Message {
    #[serde(rename = "Date")]
    date: String,
    #[serde(rename = "Timestamp")]
    timestamp: i64,
    #[serde(rename = "Direction")]
    direction: String,
    #[serde(rename = "Phone")]
    phone_number: String,
    #[serde(rename = "Text")]
    text: String,
    #[serde(rename = "Service")]
    service: String,
    #[serde(rename = "iMessage")]
    is_imessage: bool,
    #[serde(rename = "Attachments")]
    has_attachments: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Attachment {
    date: String,
    timestamp: i64,
    direction: String,
    phone_number: String,
    mime_type: String,
    filename: String,
    transfer_name: String,
}

struct FilterOptions {
    phone_numbers: Vec<String>,
    start_date: Option<chrono::NaiveDate>,
    end_date: Option<chrono::NaiveDate>,
    ignore_country_code: bool,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("CERBERUS ERROR: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        std::process::exit(1);
    }

    let case_name = &args[1];
    let filters = parse_args(&args[2..])?;

    let case = Case::new(case_name.clone())?;
    case.open("cerberus")?;

    print_header();

    case.log("CERBERUS — Parsing SMS/MMS by Contact", None)?;

    let backup_path = find_backup(&case)?;
    println!("✓ Found backup: {}", backup_path.display());

    let sms_db_path = find_sms_db(&backup_path)?;
    println!("✓ Located sms.db");

    let (messages, attachments) = extract_all_messages(&sms_db_path)?;
    println!("✓ Extracted {} messages", messages.len());
    println!("✓ Found {} attachments", attachments.len());

    let filtered_messages = apply_filters(&messages, &filters);
    let filtered_attachments = apply_filters(&attachments, &filters);

    println!(
        "✓ After filtering: {} messages, {} attachments",
        filtered_messages.len(),
        filtered_attachments.len()
    );

    if filtered_messages.is_empty() && filtered_attachments.is_empty() {
        println!("\n⚠️  No data matched filters");
        return Ok(());
    }

    let grouped_messages = group_by_phone(&filtered_messages);
    let grouped_attachments = group_by_phone(&filtered_attachments);

    let evidence_sms = case.evidence_path("sms");
    let evidence_mms = case.evidence_path("mms");
    let evidence_unknown = case.root_path().join("evidence/unknown");
    fs::create_dir_all(&evidence_sms)?;
    fs::create_dir_all(&evidence_mms)?;
    fs::create_dir_all(&evidence_unknown)?;

    for (phone, msgs) in &grouped_messages {
        let sanitized = sanitize_phone(phone);

        if phone == "UNKNOWN" {
            let date = chrono::Local::now().format("%Y%m%d").to_string();
            export_messages(
                msgs,
                &evidence_unknown.join(format!("sms_no_caller_id_{}.csv", date)),
                &evidence_unknown.join(format!("sms_no_caller_id_{}.json", date)),
            )?;
            println!("✓ Exported {} unknown messages", msgs.len());
        } else {
            export_messages(
                msgs,
                &evidence_sms.join(format!("sms_{}.csv", sanitized)),
                &evidence_sms.join(format!("sms_{}.json", sanitized)),
            )?;
            println!("✓ Exported {} messages for {}", msgs.len(), phone);
        }
    }

    for (phone, atts) in &grouped_attachments {
        let sanitized = sanitize_phone(phone);

        let contact_dir = if phone == "UNKNOWN" {
            evidence_mms.join("unknown")
        } else {
            evidence_mms.join(&sanitized)
        };
        fs::create_dir_all(&contact_dir)?;

        let mut copied_count = 0;
        for att in atts {
            if copy_attachment(&backup_path, att, &contact_dir).is_ok() {
                copied_count += 1;
            }
        }

        if phone == "UNKNOWN" {
            let date = chrono::Local::now().format("%Y%m%d").to_string();
            export_attachments(
                atts,
                &evidence_unknown.join(format!("mms_no_caller_id_{}.csv", date)),
                &evidence_unknown.join(format!("mms_no_caller_id_{}.json", date)),
            )?;
        } else {
            export_attachments(
                atts,
                &evidence_mms.join(format!("mms_{}.csv", sanitized)),
                &evidence_mms.join(format!("mms_{}.json", sanitized)),
            )?;
        }
        println!(
            "✓ Exported {} attachments ({} files copied) for {}",
            atts.len(),
            copied_count,
            phone
        );
    }

    case.log(
        &format!(
            "CERBERUS COMPLETE — {} contacts processed",
            grouped_messages.len()
        ),
        None,
    )?;

    println!("\n✓ CERBERUS SUCCESS");
    println!("  SMS: {}", evidence_sms.display());
    println!("  MMS: {}", evidence_mms.display());

    Ok(())
}

fn print_header() {
    println!(
        r#"
    ╔═══════════════════════════════════════════════════════════════════╗
    ║ ██████╗███████╗██████╗ ██████╗ ███████╗██████╗ ██╗   ██╗███████╗║
    ║██╔════╝██╔════╝██╔══██╗██╔══██╗██╔════╝██╔══██╗██║   ██║██╔════╝║
    ║██║     █████╗  ██████╔╝██████╔╝█████╗  ██████╔╝██║   ██║███████╗║
    ║██║     ██╔══╝  ██╔══██╗██╔══██╗██╔══╝  ██╔══██╗██║   ██║╚════██║║
    ║╚██████╗███████╗██║  ██║██████╔╝███████╗██║  ██║╚██████╔╝███████║║
    ║ ╚═════╝╚══════╝╚═╝  ╚═╝╚═════╝ ╚══════╝╚═╝  ╚═╝ ╚═════╝ ╚══════╝║
    ║                   THREE-HEADED GUARDIAN OF MESSAGES               ║
    ╚═══════════════════════════════════════════════════════════════════╝
    "#
    );
}

fn print_usage() {
    println!(
        r#"
CERBERUS - SMS/MMS Extractor

USAGE:
    cerberus <case_name> [OPTIONS]

OPTIONS:
    --phone <number>, -p      Filter by phone number (repeatable)
    --start-date YYYY-MM-DD   Filter from this date
    --end-date YYYY-MM-DD     Filter to this date
    --ignore-country-code     Match without country code
    --help, -h                Show help

EXAMPLES:
    cerberus my_case
    cerberus my_case --phone 5555555555
    cerberus my_case -p 5555555555 -s 2024-01-01 -e 2024-12-31 -i
"#
    );
}

fn parse_args(args: &[String]) -> Result<FilterOptions> {
    let mut filters = FilterOptions {
        phone_numbers: Vec::new(),
        start_date: None,
        end_date: None,
        ignore_country_code: false,
    };

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--phone" | "-p" => {
                if i + 1 >= args.len() {
                    bail!("--phone requires a number");
                }
                filters.phone_numbers.push(args[i + 1].clone());
                i += 2;
            }
            "--start-date" | "-s" => {
                if i + 1 >= args.len() {
                    bail!("--start-date requires YYYY-MM-DD");
                }
                filters.start_date = Some(chrono::NaiveDate::parse_from_str(
                    &args[i + 1],
                    "%Y-%m-%d",
                )?);
                i += 2;
            }
            "--end-date" | "-e" => {
                if i + 1 >= args.len() {
                    bail!("--end-date requires YYYY-MM-DD");
                }
                filters.end_date = Some(chrono::NaiveDate::parse_from_str(
                    &args[i + 1],
                    "%Y-%m-%d",
                )?);
                i += 2;
            }
            "--ignore-country-code" | "-i" => {
                filters.ignore_country_code = true;
                i += 1;
            }
            "--help" | "-h" => {
                print_usage();
                std::process::exit(0);
            }
            _ => {
                bail!("Unknown option: {}", args[i]);
            }
        }
    }

    Ok(filters)
}

fn apply_filters<T: HasPhone + HasTimestamp + Clone>(items: &[T], filters: &FilterOptions) -> Vec<T> {
    items
        .iter()
        .filter(|item| {
            if !filters.phone_numbers.is_empty() {
                let phone = item.phone();
                let matched = filters.phone_numbers.iter().any(|filter_phone| {
                    if filters.ignore_country_code {
                        let phone_digits: String = phone.chars().filter(|c| c.is_numeric()).collect();
                        let filter_digits: String =
                            filter_phone.chars().filter(|c| c.is_numeric()).collect();
                        phone_digits.ends_with(&filter_digits) || filter_digits.ends_with(&phone_digits)
                    } else {
                        phone.contains(filter_phone) || filter_phone.contains(phone)
                    }
                });

                if !matched {
                    return false;
                }
            }

            let timestamp = item.timestamp();
            let date = DateTime::<Utc>::from_timestamp(timestamp, 0).map(|dt| dt.date_naive());

            if let Some(date) = date {
                if let Some(start) = filters.start_date {
                    if date < start {
                        return false;
                    }
                }

                if let Some(end) = filters.end_date {
                    if date > end {
                        return false;
                    }
                }
            }

            true
        })
        .cloned()
        .collect()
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

fn find_sms_db(backup_path: &PathBuf) -> Result<PathBuf> {
    let manifest_db = backup_path.join("Manifest.db");
    let conn = Connection::open(manifest_db)?;

    let mut stmt = conn.prepare("SELECT fileID FROM Files WHERE relativePath = 'Library/SMS/sms.db'")?;

    let file_id: String = stmt
        .query_row([], |row| row.get(0))
        .context("sms.db not found")?;

    let prefix = &file_id[0..2];
    let sms_path = backup_path.join(prefix).join(&file_id);

    if !sms_path.exists() {
        bail!("sms.db not found at: {}", sms_path.display());
    }

    Ok(sms_path)
}

fn extract_all_messages(sms_db: &PathBuf) -> Result<(Vec<Message>, Vec<Attachment>)> {
    let conn = Connection::open(sms_db)?;

    let mut stmt = conn.prepare(
        r#"
        SELECT 
            m.date,
            m.is_from_me,
            m.text,
            m.service,
            h.id as phone_number,
            (SELECT COUNT(*) FROM message_attachment_join WHERE message_id = m.ROWID) as att_count
        FROM message m
        LEFT JOIN chat_message_join cmj ON m.ROWID = cmj.message_id
        LEFT JOIN chat c ON cmj.chat_id = c.ROWID
        LEFT JOIN handle h ON c.room_name = h.id OR m.handle_id = h.ROWID
        ORDER BY m.date
    "#,
    )?;

    let messages = stmt
        .query_map([], |row| {
            let date_ns: i64 = row.get(0)?;
            let timestamp = date_ns / 1_000_000_000 + 978307200;
            let dt = DateTime::<Utc>::from_timestamp(timestamp, 0).unwrap_or_default();

            let is_from_me: i32 = row.get(1)?;
            let text: Option<String> = row.get(2)?;
            let service: Option<String> = row.get(3)?;
            let phone: Option<String> = row.get(4)?;
            let att_count: i32 = row.get(5)?;

            Ok(Message {
                date: dt.format("%Y-%m-%d %H:%M:%S").to_string(),
                timestamp,
                direction: if is_from_me == 1 {
                    "Sent".to_string()
                } else {
                    "Received".to_string()
                },
                phone_number: phone.unwrap_or_else(|| "UNKNOWN".to_string()),
                text: text.unwrap_or_default(),
                service: service.as_ref().map(|s| s.clone()).unwrap_or_else(|| "SMS".to_string()),
                is_imessage: service.as_deref() == Some("iMessage"),
                has_attachments: att_count > 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(
        r#"
        SELECT 
            m.date,
            m.is_from_me,
            h.id as phone_number,
            a.mime_type,
            a.filename,
            a.transfer_name
        FROM message m
        JOIN message_attachment_join maj ON m.ROWID = maj.message_id
        JOIN attachment a ON maj.attachment_id = a.ROWID
        LEFT JOIN chat_message_join cmj ON m.ROWID = cmj.message_id
        LEFT JOIN chat c ON cmj.chat_id = c.ROWID
        LEFT JOIN handle h ON c.room_name = h.id OR m.handle_id = h.ROWID
        WHERE a.filename IS NOT NULL
        ORDER BY m.date
    "#,
    )?;

    let attachments = stmt
        .query_map([], |row| {
            let date_ns: i64 = row.get(0)?;
            let timestamp = date_ns / 1_000_000_000 + 978307200;
            let dt = DateTime::<Utc>::from_timestamp(timestamp, 0).unwrap_or_default();

            let is_from_me: i32 = row.get(1)?;
            let phone: Option<String> = row.get(2)?;
            let mime: Option<String> = row.get(3)?;
            let filename: Option<String> = row.get(4)?;
            let transfer: Option<String> = row.get(5)?;

            Ok(Attachment {
                date: dt.format("%Y-%m-%d %H:%M:%S").to_string(),
                timestamp,
                direction: if is_from_me == 1 {
                    "Sent".to_string()
                } else {
                    "Received".to_string()
                },
                phone_number: phone.unwrap_or_else(|| "UNKNOWN".to_string()),
                mime_type: mime.unwrap_or_else(|| "unknown".to_string()),
                filename: filename.unwrap_or_else(|| "unknown".to_string()),
                transfer_name: transfer.unwrap_or_default(),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok((messages, attachments))
}

fn group_by_phone<T: Clone>(items: &[T]) -> HashMap<String, Vec<T>>
where
    T: HasPhone,
{
    let mut groups: HashMap<String, Vec<T>> = HashMap::new();

    for item in items {
        let phone = item.phone().to_string();
        groups.entry(phone).or_insert_with(Vec::new).push(item.clone());
    }

    groups
}

trait HasPhone {
    fn phone(&self) -> &str;
}

trait HasTimestamp {
    fn timestamp(&self) -> i64;
}

impl HasPhone for Message {
    fn phone(&self) -> &str {
        &self.phone_number
    }
}

impl HasTimestamp for Message {
    fn timestamp(&self) -> i64 {
        self.timestamp
    }
}

impl HasPhone for Attachment {
    fn phone(&self) -> &str {
        &self.phone_number
    }
}

impl HasTimestamp for Attachment {
    fn timestamp(&self) -> i64 {
        self.timestamp
    }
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

fn export_messages(messages: &[Message], csv_path: &PathBuf, json_path: &PathBuf) -> Result<()> {
    let mut wtr = csv::Writer::from_path(csv_path)?;

    // Column names match PSYCHE expectations
    wtr.write_record(&[
        "Date",
        "Timestamp",
        "Direction",
        "Phone",
        "Text",
        "Service",
        "iMessage",
        "Attachments",
    ])?;

    for msg in messages {
        wtr.write_record(&[
            &msg.date,
            &msg.timestamp.to_string(),
            &msg.direction,
            &msg.phone_number,
            &msg.text,
            &msg.service,
            &msg.is_imessage.to_string(),
            &msg.has_attachments.to_string(),
        ])?;
    }
    wtr.flush()?;

    let json = serde_json::to_string_pretty(messages)?;
    fs::write(json_path, json)?;

    Ok(())
}

fn export_attachments(attachments: &[Attachment], csv_path: &PathBuf, json_path: &PathBuf) -> Result<()> {
    let mut wtr = csv::Writer::from_path(csv_path)?;
    wtr.write_record(&[
        "Date",
        "Timestamp",
        "Direction",
        "Phone",
        "MimeType",
        "Filename",
        "TransferName",
    ])?;

    for att in attachments {
        wtr.write_record(&[
            &att.date,
            &att.timestamp.to_string(),
            &att.direction,
            &att.phone_number,
            &att.mime_type,
            &att.filename,
            &att.transfer_name,
        ])?;
    }
    wtr.flush()?;

    let json = serde_json::to_string_pretty(attachments)?;
    fs::write(json_path, json)?;

    Ok(())
}

fn copy_attachment(backup_path: &PathBuf, att: &Attachment, dest_dir: &PathBuf) -> Result<()> {
    // MMS attachments are stored with tilde paths in backup
    let filename = att.filename.trim_start_matches('~');

    // Strategy 1: Direct hash of MediaDomain path
    let path_to_hash = format!("MediaDomain{}", filename);
    let mut hasher = Sha1::new();
    hasher.update(path_to_hash.as_bytes());
    let hash = format!("{:x}", hasher.finalize());

    let prefix = &hash[0..2];
    let source = backup_path.join(prefix).join(&hash);

    if source.exists() {
        let dest_filename = att.transfer_name.split('/').last().unwrap_or(&att.transfer_name);
        let dest = dest_dir.join(dest_filename);
        fs::copy(&source, &dest)?;
        return Ok(());
    }

    // Strategy 2: Try CameraRollDomain
    let path_to_hash2 = format!("CameraRollDomain{}", filename);
    let mut hasher2 = Sha1::new();
    hasher2.update(path_to_hash2.as_bytes());
    let hash2 = format!("{:x}", hasher2.finalize());

    let prefix2 = &hash2[0..2];
    let source2 = backup_path.join(prefix2).join(&hash2);

    if source2.exists() {
        let dest_filename = att.transfer_name.split('/').last().unwrap_or(&att.transfer_name);
        let dest = dest_dir.join(dest_filename);
        fs::copy(&source2, &dest)?;
        return Ok(());
    }

    // Strategy 3: Search for file by name in backup
    let search_name = att.transfer_name.split('/').last().unwrap_or(&att.transfer_name);

    for entry in fs::read_dir(backup_path)? {
        let entry = entry?;
        let subdir = entry.path();

        if subdir.is_dir() {
            for file_entry in fs::read_dir(&subdir)? {
                let file_entry = file_entry?;
                let file_path = file_entry.path();

                if file_path.is_file() {
                    let dest_filename = search_name;
                    let dest = dest_dir.join(dest_filename);

                    if fs::copy(&file_path, &dest).is_ok() {
                        return Ok(());
                    }
                }
            }
        }
    }

    println!("⚠ Attachment not found: {}", att.filename);
    bail!("Attachment not found")
}
