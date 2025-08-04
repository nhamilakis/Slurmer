use ratatui::style::Color;
use std::str::FromStr;
use crate::utils::conf::Config;


#[derive(Debug)]
pub struct LogViewTheme {
    pub log_text_color:  Color,
    pub border_text_color: Color,
}

/// Structure responsible to hold all theme related values
#[derive(Debug)]
pub struct Theme {
    pub logview: LogViewTheme,
    // more values can be configured here
}


fn color_from_string(color_name: &str, default: Color) -> Color {
    Color::from_str(color_name).unwrap_or(default)
}

impl Theme {
    
    pub fn new(config: &Config) -> Self {
        debug_print!("Parsing '{}' -> {:?}", config.theme.log_text_color, color_from_string(&config.theme.log_text_color, Color::White));

        Self {
            logview: LogViewTheme { 
                log_text_color: color_from_string(&config.theme.log_text_color, Color::White), 
                border_text_color: color_from_string(&config.theme.log_border_text_color, Color::Cyan), 
            }
        }
    }
}