use color_eyre::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use clap::Parser;


mod app;
mod slurm;
mod ui;
mod utils;

use app::App;

#[derive(Parser, Debug)]
#[command(name = "slurmer")]
#[command(about = "Optional arguments for slurmer app")]
struct Cli {
    #[arg(short, long)]
    no_user: bool,
    
    #[arg(short, long)]
    debug: bool,

    #[arg(short, long, default_value_t=10)]
    refresh_rate: u64
    
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize debug mode
    utils::debug::init_debug(cli.debug);
    
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run it
    let mut app = App::new(cli.no_user, Some(cli.refresh_rate))?;
    let result = app.run(&mut terminal);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    // Handle any errors that occurred during execution
    if let Err(err) = result {
        eprintln!("{:?}", err);
        return Err(err);
    }

    Ok(())
}
