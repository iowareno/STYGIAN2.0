use anyhow::Result;
use stygian2::prepare_data_roots;

fn main() -> Result<()> {
    let roots = prepare_data_roots()?;
    println!("Vox ready. Audio/transcription outputs will live in {}", roots.evidence.display());
    println!("(Audio conversion and STT wiring to follow from NEMESIS modules.)");
    Ok(())
}

