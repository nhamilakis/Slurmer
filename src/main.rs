use color_eyre::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

// Macro print using debug flag
#[macro_export]
macro_rules! debug_print {
    ($($arg:tt)*) => {
        if $crate::utils::debug::is_debug_enabled() {
            let msg = format!("[DEBUG] {}", format!($($arg)*));
            $crate::utils::debug::write_to_debug_file(&format!("{}\n", msg));
        }
    };
}

mod app;
mod slurm;
mod ui;
mod utils;

use app::App;


fn main() -> Result<()> {
    // Set debug logs (maybe that could be a flag somehow ?)
    utils::debug::init_debug(false);
    
    // Load configurations
    let config = utils::conf::Config::load()?;

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run it
    let mut app = App::new(config)?;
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
