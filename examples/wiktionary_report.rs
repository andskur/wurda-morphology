//! Emits `ComparisonReport::to_markdown()` for a Wiktextract JSONL file.

#[cfg(feature = "authoring")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("WURDA_EXTRACT_PATH").ok())
        .ok_or("pass extract path as argv[1] or WURDA_EXTRACT_PATH")?;
    let jsonl = std::fs::read_to_string(path)?;
    let morph = wurda_morphology::Morphology::builtin();
    let report =
        wurda_morphology::authoring::report::compare_extract_jsonl(morph, "gem-pro", &jsonl)?;
    print!("{}", report.to_markdown());
    Ok(())
}

#[cfg(not(feature = "authoring"))]
fn main() {
    eprintln!("enable --all-features (or --features authoring) to run wiktionary_report");
    std::process::exit(1);
}
