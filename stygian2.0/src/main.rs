use anyhow::Result;
use stygian2::prepare_data_roots;

fn main() -> Result<()> {
    let roots = prepare_data_roots()?;

    println!("STYGIAN 2.0 initialized.");
    println!("Data directories prepared:");
    println!("  backups : {}", roots.backups.display());
    println!("  evidence: {}", roots.evidence.display());
    println!("  logs    : {}", roots.logs.display());
    println!("  cases   : {}", roots.cases.display());

    println!("\nInvoke modules directly (binaries in src/bin):");
    println!("  chronos   - device backup orchestration");
    println!("  cerberus  - messaging extraction");
    println!("  acheron   - domain sorting & reconstruction");
    println!("  obolus    - notes extraction");
    println!("  tartarus  - deleted data sweeps");
    println!("  hermes    - call history extraction");
    println!("  vox       - audio/transcription");

    Ok(())
}
