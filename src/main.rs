//! Application entry point for the terminal-based Elo ranking tool.

mod app;
mod cli;
mod elo;
mod items;
mod ui;

use std::error::Error;

use clap::Parser;

use crate::app::AppState;
use crate::cli::Cli;
use crate::items::load_items;
use crate::ui::run_ui;

/// Parses arguments, loads items, runs the interactive UI, and prints final rankings.
fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let items = load_items(&cli.items_path)?;
    let mut app = AppState::new(items);

    run_ui(&mut app)?;

    for (index, entry) in app.final_rankings().iter().enumerate() {
        println!(
            "{}. {} ({})",
            index + 1,
            entry.name,
            entry.rating.round() as i64
        );
    }

    Ok(())
}
