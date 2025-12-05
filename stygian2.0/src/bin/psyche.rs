use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use stygian2::case::Case;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::Command;

#[derive(Debug, Deserialize)]
struct Message {
    #[serde(rename = "Date")]
    date: String,
    #[serde(rename = "Direction")]
    direction: String,
    #[serde(rename = "Text")]
    text: String,
    #[serde(rename = "Phone")]
    phone: String,
}

#[derive(Debug, Serialize)]
struct AnalysisReport {
    case_name: String,
    phone_number: String,
    timestamp: String,
    message_count: usize,
    sent_count: usize,
    received_count: usize,
    balance_ratio: f64,
    avg_message_length_you: f64,
    avg_message_length_them: f64,
    keyword_analysis: KeywordAnalysis,
}

#[derive(Debug, Serialize)]
struct KeywordAnalysis {
    manipulation_keywords: usize,
    affection_keywords: usize,
    request_keywords: usize,
    financial_keywords: usize,
    control_keywords: usize,
}

#[derive(Debug, Clone)]
struct RedFlag {
    file: String,
    message_num: usize,
    date: String,
    direction: String,
    text: String,
    keyword: String,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("PSYCHE ERROR: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        std::process::exit(1);
    }

    if args.contains(&"--help".to_string()) || args.contains(&"-h".to_string()) {
        print_usage();
        return Ok(());
    }

    let case_name = &args[1];
    let (csv_files, model) = parse_args(&args[2..])?;

    if csv_files.is_empty() {
        println!("⚠️  No CSV files specified. Use --csv to specify files.\n");
        print_usage();
        return Ok(());
    }

    let case = Case::new(case_name.clone())?;
    case.open("psyche")?;

    print_header();

    println!("📊 Analysis Configuration:");
    println!("  Model: {}", model);
    println!("  CSV Files: {}", csv_files.len());
    for csv in &csv_files {
        println!("    - {}", csv);
    }
    println!();

    case.log(
        &format!("PSYCHE – Analyzing {} CSV files with {}", csv_files.len(), model),
        None,
    )?;

    loop {
        println!("╔═══════════════════════════════════════════════════════════════════╗");
        println!("║                    PSYCHE ANALYSIS MENU                           ║");
        println!("╚═══════════════════════════════════════════════════════════════════╝\n");

        println!("1. Computational analysis");
        println!("2. AI psychological assessment");
        println!("3. Detect red flag messages");
        println!("4. Generate legal brief");
        println!("5. Interactive Q&A session");
        println!("6. Compare conversations");
        println!("7. Export complete report");
        println!("8. Exit");

        print!("\nSelect option (1-8): ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match input.trim() {
            "1" => analyze_computational(&case, &csv_files)?,
            "2" => analyze_ai(&case, &csv_files, &model)?,
            "3" => detect_red_flags(&case, &csv_files)?,
            "4" => generate_legal_brief(&case, &csv_files, &model)?,
            "5" => interactive_qa(&case, &csv_files, &model)?,
            "6" => compare_conversations(&case, &csv_files, &model)?,
            "7" => export_complete_report(&case)?,
            "8" => {
                println!("\n✓ PSYCHE session complete");
                break;
            }
            _ => println!("Invalid option. Try again."),
        }
    }

    Ok(())
}

fn parse_args(args: &[String]) -> Result<(Vec<String>, String)> {
    let mut csv_files = Vec::new();
    let mut model = "gemma2:27b".to_string();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--csv" | "-c" => {
                if i + 1 >= args.len() {
                    bail!("--csv requires a file path");
                }
                csv_files.push(args[i + 1].clone());
                i += 2;
            }
            "--model" | "-m" => {
                if i + 1 >= args.len() {
                    bail!("--model requires a model name");
                }
                model = args[i + 1].clone();
                i += 2;
            }
            _ => {
                bail!("Unknown option: {}", args[i]);
            }
        }
    }

    Ok((csv_files, model))
}

fn print_header() {
    println!(
        r#"
    ╔═══════════════════════════════════════════════════════════════════╗
    ║ ██████╗ ███████╗██╗   ██╗ ██████╗██╗  ██╗███████╗               ║
    ║ ██╔══██╗██╔════╝╚██╗ ██╔╝██╔════╝██║  ██║██╔════╝               ║
    ║ ██████╔╝███████╗ ╚████╔╝ ██║     ███████║█████╗                 ║
    ║ ██╔═══╝ ╚════██║  ╚██╔╝  ██║     ██╔══██║██╔══╝                 ║
    ║ ██║     ███████║   ██║   ╚██████╗██║  ██║███████╗               ║
    ║ ╚═╝     ╚══════╝   ╚═╝    ╚═════╝╚═╝  ╚═╝╚══════╝               ║
    ║           GODDESS OF THE SOUL - RELATIONSHIP ANALYZER            ║
    ╚═══════════════════════════════════════════════════════════════════╝
    "#
    );
}

fn print_usage() {
    println!(
        r#"
PSYCHE - AI-Powered Relationship Analysis

USAGE:
    psyche <case_name> --csv <file1.csv> [--csv <file2.csv>] [OPTIONS]

OPTIONS:
    --csv <file>, -c <file>    CSV file to analyze (repeatable)
    --model <name>, -m <name>  Ollama model (default: gemma2:27b)
    --help, -h                 Show this help

EXAMPLES:
    psyche my_case --csv messages.csv
    psyche my_case -c msg1.csv -c msg2.csv -m gemma2:27b
"#
    );
}

fn analyze_computational(case: &Case, csv_files: &[String]) -> Result<()> {
    println!("\n🔍 Running computational analysis...\n");

    let mut all_reports = Vec::new();

    for csv_path in csv_files {
        let messages = load_messages(csv_path)?;
        let report = compute_analysis(&messages, case)?;

        print_analysis_report(&report);
        all_reports.push(report);

        println!();
        for _ in 0..70 {
            print!("─");
        }
        println!("\n");
    }

    let output_path = case.path("psyche").join("analysis_computational.json");
    fs::create_dir_all(case.path("psyche"))?;
    fs::write(&output_path, serde_json::to_string_pretty(&all_reports)?)?;

    println!("✓ Report saved: {}", output_path.display());
    case.log("Computational analysis complete", None)?;

    Ok(())
}

fn analyze_ai(case: &Case, csv_files: &[String], model: &str) -> Result<()> {
    if !check_ollama() {
        println!("\n⚠️  Ollama not installed or not running");
        return Ok(());
    }

    if !check_model(model)? {
        println!("\n⚠️  Model '{}' not found", model);
        println!("Install: ollama pull {}", model);
        return Ok(());
    }

    println!("\n🤖 Running AI assessment with {}...\n", model);

    let mut full_response = String::new();

    for csv_path in csv_files {
        println!("Analyzing: {}", csv_path);

        let messages = load_messages(csv_path)?;
        let report = compute_analysis(&messages, case)?;

        let prompt = build_analysis_prompt(&report);

        println!("  Querying {} (30-60 seconds)...", model);

        let ai_response = query_ollama(&prompt, model)?;

        full_response.push_str("\n");
        for _ in 0..70 {
            full_response.push('=');
        }
        full_response.push('\n');
        full_response.push_str(&format!("ANALYSIS: {}\n", csv_path));
        for _ in 0..70 {
            full_response.push('=');
        }
        full_response.push_str("\n\n");
        full_response.push_str(&ai_response);
        full_response.push_str("\n");

        println!("  ✓ Complete\n");
    }

    println!("╔═══════════════════════════════════════════════════════════════════╗");
    println!("║             AI PSYCHOLOGICAL ASSESSMENT                           ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");
    println!("{}", full_response);

    let output_path = case.path("psyche").join("analysis_ai.txt");
    fs::create_dir_all(case.path("psyche"))?;
    fs::write(&output_path, &full_response)?;

    println!("\n✓ AI analysis saved: {}", output_path.display());

    Ok(())
}

fn detect_red_flags(case: &Case, csv_files: &[String]) -> Result<()> {
    println!("\n🚩 Detecting red flag messages...\n");

    let red_flag_keywords = [
        "always", "never", "fault", "crazy", "overreact", "money", "loan", "owe", "pay me",
        "help me", "you made me", "you deserve", "nobody else", "jealous", "controlling",
        "paranoid",
    ];

    let mut all_red_flags: Vec<RedFlag> = Vec::new();

    for csv_path in csv_files {
        println!("Scanning: {}", csv_path);

        let messages = load_messages(csv_path)?;

        for (i, msg) in messages.iter().enumerate() {
            let text_lower = msg.text.to_lowercase();

            for keyword in &red_flag_keywords {
                if text_lower.contains(keyword) {
                    all_red_flags.push(RedFlag {
                        file: csv_path.clone(),
                        message_num: i + 1,
                        date: msg.date.clone(),
                        direction: msg.direction.clone(),
                        text: msg.text.clone(),
                        keyword: keyword.to_string(),
                    });
                }
            }
        }
    }

    if all_red_flags.is_empty() {
        println!("\n✓ No red flag keywords detected");
    } else {
        println!("\nFound {} messages:\n", all_red_flags.len());

        for flag in &all_red_flags {
            println!("═══════════════════════════════════════════════════════");
            println!("FILE: {}", flag.file);
            println!("MESSAGE #{} - {} - {}", flag.message_num, flag.date, flag.direction);
            println!("Keyword: '{}'", flag.keyword);
            println!("Text: {}", flag.text);
            println!();
        }

        let output_path = case.path("psyche").join("red_flags.txt");
        fs::create_dir_all(case.path("psyche"))?;
        let mut content = format!("RED FLAG MESSAGES\nTotal: {}\n\n", all_red_flags.len());

        for flag in &all_red_flags {
            content.push_str(&format!("FILE: {}\n", flag.file));
            content.push_str(&format!("MESSAGE #{}\n", flag.message_num));
            content.push_str(&format!("Date: {}\n", flag.date));
            content.push_str(&format!("Direction: {}\n", flag.direction));
            content.push_str(&format!("Keyword: '{}'\n", flag.keyword));
            content.push_str(&format!("Text: {}\n\n", flag.text));
        }

        fs::write(&output_path, content)?;
        println!("✓ Saved: {}", output_path.display());
    }

    Ok(())
}

fn generate_legal_brief(case: &Case, csv_files: &[String], model: &str) -> Result<()> {
    if !check_ollama() {
        println!("\n⚠️  Ollama required");
        return Ok(());
    }

    println!("\n⚖️  Generating legal brief with {}...\n", model);

    let mut summaries = Vec::new();

    for csv_path in csv_files {
        let messages = load_messages(csv_path)?;
        let report = compute_analysis(&messages, case)?;

        summaries.push(format!(
            "File: {}\nPhone: {}\nMessages: {} (Sent: {}, Received: {})\nBalance: {:.2}",
            csv_path, report.phone_number, report.message_count, report.sent_count, report.received_count,
            report.balance_ratio
        ));
    }

    let prompt = format!(
        r#"You are a legal expert preparing evidence for court.

CASE: {}
FILES: {}

SUMMARIES:

{}

Generate professional legal brief with:
1. Executive Summary
2. Evidence Summary
3. Behavioral Analysis
4. Court Concerns
5. Recommendations

Format for court submission."#,
        case.name,
        csv_files.len(),
        summaries.join("\n\n")
    );

    let brief = query_ollama(&prompt, model)?;

    let timestamp = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let full_brief = format!(
        r#"
═══════════════════════════════════════════════════════════════════
                    LEGAL BRIEF - DIGITAL EVIDENCE
═══════════════════════════════════════════════════════════════════

CASE: {}
DATE: {}
TOOL: PSYCHE with {}

═══════════════════════════════════════════════════════════════════

{}
"#,
        case.name, timestamp, model, brief
    );

    println!("{}", full_brief);

    fs::create_dir_all(case.path("psyche"))?;
    let output_path = case.path("psyche").join("legal_brief.txt");
    fs::write(&output_path, full_brief)?;

    println!("\n✓ Saved: {}", output_path.display());

    Ok(())
}

fn interactive_qa(case: &Case, csv_files: &[String], model: &str) -> Result<()> {
    if !check_ollama() {
        println!("\n⚠️  Ollama not running");
        return Ok(());
    }

    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!("║              INTERACTIVE Q&A SESSION                              ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝");
    println!("\nUsing: {}\nType 'done' to exit.\n", model);

    let mut all_messages = Vec::new();
    for csv_path in csv_files {
        let messages = load_messages(csv_path)?;
        all_messages.extend(messages);
    }

    loop {
        print!("\nQuery: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input.eq_ignore_ascii_case("done") {
            break;
        }

        println!("\n🤖 Analyzing...\n");

        let sample: Vec<String> = all_messages
            .iter()
            .take(100)
            .map(|m| format!("{} ({}): {}", m.direction, m.date, m.text))
            .collect();

        let prompt = format!(
            r#"Analyze messages for legal case.

Query: {}

Messages:

{}

Provide:
1. Answer
2. Examples
3. Severity (Low/Medium/High)
4. Legal recommendations"#,
            input,
            sample.join("\n")
        );

        let response = query_ollama(&prompt, model)?;

        println!("╔═══════════════════════════════════════════════════════════════════╗");
        println!("║                        RESPONSE                                   ║");
        println!("╚═══════════════════════════════════════════════════════════════════╝\n");
        println!("{}\n", response);
    }

    println!("\n✓ Q&A complete");

    Ok(())
}

fn compare_conversations(case: &Case, csv_files: &[String], model: &str) -> Result<()> {
    if csv_files.len() < 2 {
        println!("\n⚠️  Need 2+ files to compare");
        return Ok(());
    }

    if !check_ollama() {
        println!("\n⚠️  Ollama required");
        return Ok(());
    }

    println!("\n📊 Comparing {} conversations...\n", csv_files.len());

    let mut summaries = Vec::new();

    for csv_path in csv_files {
        let messages = load_messages(csv_path)?;
        let report = compute_analysis(&messages, case)?;

        summaries.push(format!(
            "Phone: {}\n  Messages: {}\n  Balance: {:.2}\n  Manipulation: {}",
            report.phone_number,
            report.message_count,
            report.balance_ratio,
            report.keyword_analysis.manipulation_keywords
        ));

        print_analysis_report(&report);
        println!();
        for _ in 0..70 {
            print!("─");
        }
        println!("\n");
    }

    let prompt = format!(
        r#"Compare {} relationships:

{}

Analysis:
1. Healthiest dynamics?
2. Most concerning imbalance?
3. Exploitation patterns?
4. Legal/safety concerns?

Professional court assessment."#,
        csv_files.len(),
        summaries.join("\n\n")
    );

    let comparison = query_ollama(&prompt, model)?;

    println!("╔═══════════════════════════════════════════════════════════════════╗");
    println!("║              COMPARISON ANALYSIS                                  ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");
    println!("{}", comparison);

    fs::create_dir_all(case.path("psyche"))?;
    let output_path = case.path("psyche").join("comparison.txt");
    fs::write(&output_path, comparison)?;

    println!("\n✓ Saved: {}", output_path.display());

    Ok(())
}

fn export_complete_report(case: &Case) -> Result<()> {
    println!("\n📄 Exporting report...\n");

    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let report_dir = case.path("psyche").join(format!("report_{}", timestamp));
    fs::create_dir_all(&report_dir)?;

    let psyche_dir = case.path("psyche");

    for entry in fs::read_dir(&psyche_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            let filename = path.file_name().unwrap();
            fs::copy(&path, report_dir.join(filename))?;
        }
    }

    println!("✓ Exported: {}", report_dir.display());

    Ok(())
}

fn load_messages(csv_path: &str) -> Result<Vec<Message>> {
    let mut rdr = csv::Reader::from_path(csv_path)?;
    let messages: Vec<Message> = rdr.deserialize().filter_map(Result::ok).collect();

    if messages.is_empty() {
        bail!("No messages in {}", csv_path);
    }

    Ok(messages)
}

fn compute_analysis(messages: &[Message], case: &Case) -> Result<AnalysisReport> {
    let sent = messages.iter().filter(|m| m.direction == "Sent").count();
    let received = messages.len().saturating_sub(sent);

    let balance = if received > 0 {
        sent as f64 / received as f64
    } else {
        0.0
    };

    let avg_you: f64 = messages
        .iter()
        .filter(|m| m.direction == "Sent")
        .map(|m| m.text.len() as f64)
        .sum::<f64>()
        / sent.max(1) as f64;

    let avg_them: f64 = messages
        .iter()
        .filter(|m| m.direction == "Received")
        .map(|m| m.text.len() as f64)
        .sum::<f64>()
        / received.max(1) as f64;

    let keywords = analyze_keywords(messages);

    Ok(AnalysisReport {
        case_name: case.name.clone(),
        phone_number: messages.first().map(|m| m.phone.clone()).unwrap_or_default(),
        timestamp: chrono::Utc::now().to_rfc3339(),
        message_count: messages.len(),
        sent_count: sent,
        received_count: received,
        balance_ratio: balance,
        avg_message_length_you: avg_you,
        avg_message_length_them: avg_them,
        keyword_analysis: keywords,
    })
}

fn analyze_keywords(messages: &[Message]) -> KeywordAnalysis {
    let manipulation = ["always", "never", "fault", "crazy"];
    let affection = ["love", "miss", "care", "appreciate"];
    let request = ["please", "need", "help", "can you"];
    let financial = ["money", "pay", "loan", "owe", "cash"];
    let control = ["must", "should", "have to", "need to"];

    let count = |keywords: &[&str]| {
        messages
            .iter()
            .filter(|m| keywords.iter().any(|k| m.text.to_lowercase().contains(k)))
            .count()
    };

    KeywordAnalysis {
        manipulation_keywords: count(&manipulation),
        affection_keywords: count(&affection),
        request_keywords: count(&request),
        financial_keywords: count(&financial),
        control_keywords: count(&control),
    }
}

fn print_analysis_report(report: &AnalysisReport) {
    println!("╔═══════════════════════════════════════════════════════════════════╗");
    println!("║              ANALYSIS REPORT                                      ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝");
    println!("\nPhone: {}", report.phone_number);
    println!("\nMessages:");
    println!("  Total: {}", report.message_count);
    println!("  Sent: {}", report.sent_count);
    println!("  Received: {}", report.received_count);
    println!("  Balance: {:.2}", report.balance_ratio);
    println!("\nAvg Length:");
    println!("  You: {:.1} chars", report.avg_message_length_you);
    println!("  Them: {:.1} chars", report.avg_message_length_them);
    println!("\nKeywords:");
    println!(
        "  Manipulation: {}",
        report.keyword_analysis.manipulation_keywords
    );
    println!("  Affection: {}", report.keyword_analysis.affection_keywords);
    println!("  Requests: {}", report.keyword_analysis.request_keywords);
    println!("  Financial: {}", report.keyword_analysis.financial_keywords);
    println!("  Control: {}", report.keyword_analysis.control_keywords);
}

fn build_analysis_prompt(report: &AnalysisReport) -> String {
    format!(
        r#"Forensic psychologist analyzing messages for court.

METRICS:
- Total: {}
- Sent: {}
- Received: {}
- Balance: {:.2}
- Avg length A: {:.1} chars
- Avg length B: {:.1} chars
- Manipulation: {}
- Affection: {}
- Requests: {}
- Financial: {}
- Control: {}

Provide:
1. Power dynamics
2. Manipulation indicators
3. Emotional balance
4. Court red flags
5. Relationship health

Objective, cite metrics, under 500 words."#,
        report.message_count,
        report.sent_count,
        report.received_count,
        report.balance_ratio,
        report.avg_message_length_you,
        report.avg_message_length_them,
        report.keyword_analysis.manipulation_keywords,
        report.keyword_analysis.affection_keywords,
        report.keyword_analysis.request_keywords,
        report.keyword_analysis.financial_keywords,
        report.keyword_analysis.control_keywords
    )
}

fn check_ollama() -> bool {
    Command::new("ollama")
        .arg("list")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn check_model(model: &str) -> Result<bool> {
    let output = Command::new("ollama")
        .arg("list")
        .output()
        .context("Failed to run ollama")?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.contains(model))
}

fn query_ollama(prompt: &str, model: &str) -> Result<String> {
    let output = Command::new("ollama")
        .arg("run")
        .arg(model)
        .arg(prompt)
        .output()
        .context("Failed to run ollama")?;

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
