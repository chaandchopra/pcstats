use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// i3status-inspired configuration for pcstats applet.
///
/// Config file location: ~/.config/pcstats/config.toml
///
/// Example config (mirrors i3status.conf style):
/// ```toml
/// [general]
/// interval = 2
/// separator = " | "
///
/// # Module ordering — only enabled modules appear, in this order
/// order = ["cpu", "memory", "battery", "wireless"]
///
/// [cpu]
/// format = "CPU {usage}%"
/// warn_threshold = 80
/// crit_threshold = 95
///
/// [memory]
/// format = "RAM {used}/{total}"
/// warn_threshold = 80
/// crit_threshold = 95
///
/// [battery]
/// format = "{status} {percentage}%"
/// warn_threshold = 30
/// crit_threshold = 15
///
/// [wireless]
/// interface = "wlan0"
/// format_up = "W {ssid} ({quality}%)"
/// format_down = "W down"
/// ```
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub general: GeneralConfig,
    #[serde(default)]
    pub cpu: CpuConfig,
    #[serde(default)]
    pub memory: MemoryConfig,
    #[serde(default)]
    pub battery: BatteryConfig,
    #[serde(default)]
    pub wireless: WirelessConfig,
    /// Custom commands: [custom.name] blocks
    #[serde(default)]
    pub custom: HashMap<String, CustomConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GeneralConfig {
    /// Refresh interval in seconds
    #[serde(default = "default_interval")]
    pub interval: u64,
    /// Separator between modules
    #[serde(default = "default_separator")]
    pub separator: String,
    /// Module order — determines which modules are shown and in what order
    #[serde(default = "default_order")]
    pub order: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CpuConfig {
    /// Format string: {usage} = CPU usage percentage
    #[serde(default = "default_cpu_format")]
    pub format: String,
    #[serde(default = "default_warn_80")]
    pub warn_threshold: u8,
    #[serde(default = "default_crit_95")]
    pub crit_threshold: u8,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MemoryConfig {
    /// Format string: {used}, {total}, {available}, {percent}
    #[serde(default = "default_mem_format")]
    pub format: String,
    #[serde(default = "default_warn_80")]
    pub warn_threshold: u8,
    #[serde(default = "default_crit_95")]
    pub crit_threshold: u8,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BatteryConfig {
    /// Format string: {status}, {percentage}, {remaining}
    #[serde(default = "default_bat_format")]
    pub format: String,
    #[serde(default = "default_bat_warn")]
    pub warn_threshold: u8,
    #[serde(default = "default_bat_crit")]
    pub crit_threshold: u8,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WirelessConfig {
    /// Network interface name
    #[serde(default = "default_interface")]
    pub interface: String,
    /// Format when connected: {ssid}, {quality}, {ip}
    #[serde(default = "default_wifi_up")]
    pub format_up: String,
    /// Format when disconnected
    #[serde(default = "default_wifi_down")]
    pub format_down: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CustomConfig {
    /// Shell command to run (via sh -c)
    pub command: String,
    /// Label prefix shown before the command output
    #[serde(default)]
    pub label: String,
}

// --- Defaults ---

fn default_interval() -> u64 { 2 }
fn default_separator() -> String { "  │  ".into() }
fn default_order() -> Vec<String> {
    vec!["cpu".into(), "memory".into(), "battery".into(), "wireless".into()]
}
fn default_cpu_format() -> String { "CPU {usage}%".into() }
fn default_mem_format() -> String { "RAM {used}/{total}".into() }
fn default_bat_format() -> String { "{status} {percentage}%".into() }
fn default_bat_warn() -> u8 { 30 }
fn default_bat_crit() -> u8 { 15 }
fn default_warn_80() -> u8 { 80 }
fn default_crit_95() -> u8 { 95 }
fn default_interface() -> String { "wlan0".into() }
fn default_wifi_up() -> String { "W {ssid} ({quality}%)".into() }
fn default_wifi_down() -> String { "W down".into() }

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            interval: default_interval(),
            separator: default_separator(),
            order: default_order(),
        }
    }
}

impl Default for CpuConfig {
    fn default() -> Self {
        Self {
            format: default_cpu_format(),
            warn_threshold: default_warn_80(),
            crit_threshold: default_crit_95(),
        }
    }
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            format: default_mem_format(),
            warn_threshold: default_warn_80(),
            crit_threshold: default_crit_95(),
        }
    }
}

impl Default for BatteryConfig {
    fn default() -> Self {
        Self {
            format: default_bat_format(),
            warn_threshold: default_bat_warn(),
            crit_threshold: default_bat_crit(),
        }
    }
}

impl Default for WirelessConfig {
    fn default() -> Self {
        Self {
            interface: default_interface(),
            format_up: default_wifi_up(),
            format_down: default_wifi_down(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            cpu: CpuConfig::default(),
            memory: MemoryConfig::default(),
            battery: BatteryConfig::default(),
            wireless: WirelessConfig::default(),
            custom: HashMap::new(),
        }
    }
}

impl Config {
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("pcstats")
            .join("config.toml")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            match fs::read_to_string(&path) {
                Ok(content) => match toml::from_str(&content) {
                    Ok(config) => return config,
                    Err(e) => eprintln!("pcstats: config parse error: {e}, using defaults"),
                },
                Err(e) => eprintln!("pcstats: config read error: {e}, using defaults"),
            }
        }
        Config::default()
    }

    /// Write default config if none exists
    pub fn ensure_default() {
        let path = Self::config_path();
        if !path.exists() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(&path, DEFAULT_CONFIG);
        }
    }
}

pub const DEFAULT_CONFIG: &str = r#"# pcstats — COSMIC panel applet configuration
# Inspired by i3status config format
# Edit this file and restart the applet to apply changes.

[general]
# Refresh interval in seconds
interval = 2
# Separator between modules in the panel
separator = "  │  "
# Module order — only listed modules are shown, in this order
# Available: "cpu", "memory", "battery", "wireless"
order = ["cpu", "memory", "battery", "wireless"]

[cpu]
# Available placeholders: {usage}
format = "CPU {usage}%"
warn_threshold = 80
crit_threshold = 95

[memory]
# Available placeholders: {used}, {total}, {available}, {percent}
format = "RAM {used}/{total}"
warn_threshold = 80
crit_threshold = 95

[battery]
# Available placeholders: {status}, {percentage}, {remaining}
format = "{status} {percentage}%"
# Warning when battery drops below this %
warn_threshold = 30
# Critical when battery drops below this %
crit_threshold = 15

[wireless]
# Network interface (use `ip link` to find yours)
interface = "wlan0"
# Available placeholders: {ssid}, {quality}, {ip}
format_up = "W {ssid} ({quality}%)"
format_down = "W down"

# Custom commands — add "custom.<name>" to the order list to enable
# You can define as many as you want.
#
# [custom.uptime]
# command = "uptime -p | cut -d' ' -f2-"
# label = "UP"
#
# [custom.kernel]
# command = "uname -r"
# label = "K"
#
# [custom.updates]
# command = "apt list --upgradable 2>/dev/null | tail -n +2 | wc -l"
# label = "UPD"
#
# Then add to order:
# order = ["cpu", "memory", "battery", "wireless", "custom.uptime", "custom.kernel"]
"#;
