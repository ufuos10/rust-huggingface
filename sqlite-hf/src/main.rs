use clap::Parser;
use sqlite_hf::{classify_lyrics, get_all_zeroshotcandidates, read_lyrics};

/// Classify song lyrics into genres with zero-shot classification
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Path to a text file containing the lyrics
    file: String,
}

fn main() {
    let cli = Cli::parse();

    let lyrics = read_lyrics(&cli.file);
    println!("Candidate genres: {:?}", get_all_zeroshotcandidates());

    let results = classify_lyrics(lyrics);
    for labels in results {
        for label in labels {
            println!("{}: {:.3}", label.text, label.score);
        }
    }
}
