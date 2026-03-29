use std::collections::HashMap;
use std::fs;

/// Snapshot of /proc/stat CPU counters for delta calculation
#[derive(Clone, Default)]
pub struct CpuSample {
    user: u64,
    nice: u64,
    system: u64,
    idle: u64,
    iowait: u64,
    irq: u64,
    softirq: u64,
    steal: u64,
}

impl CpuSample {
    pub fn read() -> Self {
        let stat = fs::read_to_string("/proc/stat").unwrap_or_default();
        let first = stat.lines().next().unwrap_or("");
        let vals: Vec<u64> = first
            .split_whitespace()
            .skip(1)
            .take(8)
            .filter_map(|v| v.parse().ok())
            .collect();
        Self {
            user: *vals.first().unwrap_or(&0),
            nice: *vals.get(1).unwrap_or(&0),
            system: *vals.get(2).unwrap_or(&0),
            idle: *vals.get(3).unwrap_or(&0),
            iowait: *vals.get(4).unwrap_or(&0),
            irq: *vals.get(5).unwrap_or(&0),
            softirq: *vals.get(6).unwrap_or(&0),
            steal: *vals.get(7).unwrap_or(&0),
        }
    }

    fn total(&self) -> u64 {
        self.user + self.nice + self.system + self.idle
            + self.iowait + self.irq + self.softirq + self.steal
    }

    fn idle_total(&self) -> u64 {
        self.idle + self.iowait
    }

    /// Calculate CPU usage percentage between two samples
    pub fn usage_since(&self, prev: &CpuSample) -> f64 {
        let total_diff = self.total().saturating_sub(prev.total());
        let idle_diff = self.idle_total().saturating_sub(prev.idle_total());
        if total_diff == 0 {
            return 0.0;
        }
        ((total_diff - idle_diff) as f64 / total_diff as f64) * 100.0
    }
}

/// Memory info from /proc/meminfo
pub struct MemInfo {
    pub total_mb: u64,
    pub used_mb: u64,
    pub available_mb: u64,
    pub percent: f64,
}

impl MemInfo {
    pub fn read() -> Self {
        let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let mut total_kb = 0u64;
        let mut available_kb = 0u64;

        for line in meminfo.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                total_kb = rest.split_whitespace().next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0);
            } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                available_kb = rest.split_whitespace().next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0);
            }
        }

        let used_kb = total_kb.saturating_sub(available_kb);
        let percent = if total_kb > 0 {
            (used_kb as f64 / total_kb as f64) * 100.0
        } else {
            0.0
        };

        Self {
            total_mb: total_kb / 1024,
            used_mb: used_kb / 1024,
            available_mb: available_kb / 1024,
            percent,
        }
    }
}

/// Battery info via the `battery` crate
pub struct BatInfo {
    pub percentage: f64,
    pub status: String,
    pub remaining: String,
}

impl BatInfo {
    pub fn read() -> Option<Self> {
        let manager = battery::Manager::new().ok()?;
        let bat = manager.batteries().ok()?.next()?.ok()?;

        let percentage = bat.state_of_charge().value * 100.0;
        let status = match bat.state() {
            battery::State::Charging => "CHR",
            battery::State::Discharging => "BAT",
            battery::State::Full => "FULL",
            battery::State::Empty => "EMPTY",
            _ => "UNK",
        };

        let remaining = bat.time_to_empty()
            .or(bat.time_to_full())
            .map(|t| {
                let secs = t.value as u64;
                let h = secs / 3600;
                let m = (secs % 3600) / 60;
                format!("{h}:{m:02}")
            })
            .unwrap_or_else(|| "N/A".into());

        Some(Self {
            percentage: percentage as f64,
            status: status.into(),
            remaining,
        })
    }
}

/// Wireless info from /proc/net/wireless and /sys/class/net
pub struct WifiInfo {
    pub connected: bool,
    pub ssid: String,
    pub quality: u32,
    pub ip: String,
}

impl WifiInfo {
    pub fn read(interface: &str) -> Self {
        let quality = Self::read_quality(interface);
        let connected = quality.is_some();
        let ssid = Self::read_ssid(interface);
        let ip = Self::read_ip(interface);

        Self {
            connected,
            ssid: ssid.unwrap_or_default(),
            quality: quality.unwrap_or(0),
            ip: ip.unwrap_or_else(|| "N/A".into()),
        }
    }

    fn read_quality(interface: &str) -> Option<u32> {
        let wireless = fs::read_to_string("/proc/net/wireless").ok()?;
        // Skip the two header lines
        for line in wireless.lines().skip(2) {
            let trimmed = line.trim();
            if trimmed.starts_with(interface) || trimmed.starts_with(&format!("{interface}:")) {
                // Format: "wlan0: 0000  054.  -56.  -256  ..."
                // The link quality is the 3rd field
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if let Some(quality_str) = parts.get(2) {
                    let q: f64 = quality_str.trim_end_matches('.').parse().ok()?;
                    // Quality is 0-70, convert to percentage
                    return Some(((q / 70.0) * 100.0).min(100.0) as u32);
                }
            }
        }
        None
    }

    fn read_ssid(interface: &str) -> Option<String> {
        // Try reading from /sys/class/net/<iface>/wireless/ via iwgetid
        let output = std::process::Command::new("iwgetid")
            .args([interface, "--raw"])
            .output()
            .ok()?;
        if output.status.success() {
            let ssid = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !ssid.is_empty() {
                return Some(ssid);
            }
        }
        None
    }

    fn read_ip(interface: &str) -> Option<String> {
        let output = std::process::Command::new("ip")
            .args(["-4", "-o", "addr", "show", interface])
            .output()
            .ok()?;
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            // "2: wlan0  inet 192.168.1.5/24 ..."
            for word in text.split_whitespace() {
                if word.contains('.') && word.contains('/') {
                    return Some(word.split('/').next()?.into());
                }
            }
        }
        None
    }
}

/// Run a shell command and return its trimmed stdout
pub fn run_custom_command(command: &str) -> String {
    std::process::Command::new("sh")
        .args(["-c", command])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "err".into())
}

/// All system stats bundled together for one update tick
#[derive(Clone)]
pub struct SystemStats {
    pub cpu_usage: f64,
    pub mem: MemSnapshot,
    pub bat: Option<BatSnapshot>,
    pub wifi: WifiSnapshot,
    pub custom: HashMap<String, String>,
}

#[derive(Clone)]
pub struct MemSnapshot {
    pub used_mb: u64,
    pub total_mb: u64,
    pub available_mb: u64,
    pub percent: f64,
}

#[derive(Clone)]
pub struct BatSnapshot {
    pub percentage: f64,
    pub status: String,
    pub remaining: String,
}

#[derive(Clone)]
pub struct WifiSnapshot {
    pub connected: bool,
    pub ssid: String,
    pub quality: u32,
    pub ip: String,
}

impl SystemStats {
    pub fn collect(
        prev_cpu: &CpuSample,
        interface: &str,
        custom_commands: &HashMap<String, crate::config::CustomConfig>,
    ) -> (Self, CpuSample) {
        let cpu_now = CpuSample::read();
        let cpu_usage = cpu_now.usage_since(prev_cpu);

        let mem = MemInfo::read();
        let bat = BatInfo::read();
        let wifi = WifiInfo::read(interface);

        let mut custom = HashMap::new();
        for (name, cfg) in custom_commands {
            custom.insert(name.clone(), run_custom_command(&cfg.command));
        }

        let stats = Self {
            cpu_usage,
            mem: MemSnapshot {
                used_mb: mem.used_mb,
                total_mb: mem.total_mb,
                available_mb: mem.available_mb,
                percent: mem.percent,
            },
            bat: bat.map(|b| BatSnapshot {
                percentage: b.percentage,
                status: b.status,
                remaining: b.remaining,
            }),
            wifi: WifiSnapshot {
                connected: wifi.connected,
                ssid: wifi.ssid,
                quality: wifi.quality,
                ip: wifi.ip,
            },
            custom,
        };

        (stats, cpu_now)
    }
}
