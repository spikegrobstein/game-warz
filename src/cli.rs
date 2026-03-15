//! Command-line parsing for the ranking application.

use std::path::PathBuf;

use clap::Parser;

/// Parsed command-line arguments for launching a ranking session.
#[derive(Debug, Parser)]
#[command(author, version, about = "Rank items with Elo via a terminal UI")]
pub struct Cli {
    /// Path to a text file containing one item per non-empty line.
    #[arg(value_name = "ITEMS_FILE")]
    pub items_path: PathBuf,
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::Cli;

    /// Verifies that the positional input path is parsed correctly.
    #[test]
    fn parses_items_path_argument() {
        let cli = Cli::parse_from(["game-warz", "items.txt"]);
        assert_eq!(cli.items_path.to_string_lossy(), "items.txt");
    }
}
