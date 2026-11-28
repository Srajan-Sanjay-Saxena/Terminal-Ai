mod chat;
mod cli;
mod ui;
mod welcome;

use anyhow::Result;
use clap::Parser;
use ratatui::DefaultTerminal;

use cli::Cli;
use welcome::Outcome;

fn main() -> Result<()> {
    let cli = Cli::parse();

    // ratatui::init() enters the alternate screen and installs a panic hook
    // that restores the terminal.
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &cli);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, cli: &Cli) -> Result<()> {
    if !cli.no_welcome && matches!(welcome::run(terminal)?, Outcome::Quit) {
        return Ok(());
    }
    chat::run(terminal)
}
