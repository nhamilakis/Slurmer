use serde::{Serialize, Deserialize};
use figment::{Figment, Error};

#[derive(Debug, PartialEq, Deserialize, Serialize)]
pub struct UIFilters {
    pub by_node: String,
    pub by_jobname: String,
    pub by_user: Vec<String>,
    pub by_account: Vec<String>,
    pub by_state:  Vec<String>,
    pub by_qos: Vec<String>,
    pub by_partition: Vec<String>,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
pub struct UITheme {
    pub log_text_color: String,
    pub log_border_text_color: String,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
pub struct Config { 
    pub refresh_interval: u64,
    pub columns: Vec<String>,
    pub theme: UITheme,
    pub filters: UIFilters,
}

fn get_username() -> String {
    std::env::var("USER").unwrap_or_else(|_| "unknown".to_string())
}

// The default configuration.
impl Default for Config {
    fn default() -> Self {
        Config { 
            refresh_interval: 10, // Default to 10 seconds refresh
            columns: ["ID", "NAME","USER", "State", "Time", "Node", "CPUs", "Memory", "Partition", "QoS"].into_iter().map(String::from).collect(),
            filters: UIFilters {
                by_node: "".to_string(),
                by_jobname: "".to_string(),
                by_user: vec![get_username().to_string()],
                by_account: vec![],
                by_state: vec![],
                by_qos: vec![],
                by_partition: vec![],
            },
            theme: UITheme { 
                log_text_color: "White".to_string(),
                log_border_text_color: "Cyan".to_string(),
            }
        }
    }
}

impl Config {
    // Convenience method to load with the standard figment
    pub fn load() -> Result<Config, Error> {
        Self::figment().extract()
    }

    // Provide a default provider, a `Figment`.
    pub fn figment() -> Figment {
        use figment::providers::{Env, Toml, Format, Serialized};
    
        // Use Serialized provider instead of Config directly
        Figment::from(Serialized::defaults(Config::default()))
            .merge(Toml::file("/etc/slurmer/config.toml"))
            .merge(Toml::file(format!("{}/.slurmer.toml", 
                std::env::var("HOME").unwrap_or_else(|_| ".".to_string()))))
            .merge(Env::prefixed("SLURMER_"))
    }
}