use std::sync::OnceLock;
use std::fs::OpenOptions;
use std::io::Write;

// Global debug flag
static DEBUG: OnceLock<bool> = OnceLock::new();

// Initialise the debug flag
pub fn init_debug(enabled: bool) {
    DEBUG.set(enabled).expect("Debug flag already initialized");
}


pub fn is_debug_enabled() -> bool {
    *DEBUG.get().unwrap_or(&false)
}

pub fn write_to_debug_file(msg: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("slurmer.log")
    {
        let _ = file.write_all(msg.as_bytes());
    }
}


// Macro print using debug flag
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        if $crate::utils::debug::is_debug_enabled() {
            let msg = format!("[DEBUG] {}", format!($($arg)*));
            $crate::utils::debug::write_to_debug_file(&format!("{}\n", msg));
        }
    };
}