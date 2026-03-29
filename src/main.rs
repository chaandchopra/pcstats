mod config;
mod sysinfo;

use config::Config;
use sysinfo::{CpuSample, SystemStats};

use cosmic::app::Core;
use cosmic::iced;
use cosmic::iced::Subscription;
use cosmic::iced::time;
use cosmic::widget;

const APP_ID: &str = "com.pcstats";

pub struct PcStats {
    core: Core,
    config: Config,
    stats: Option<SystemStats>,
    prev_cpu: CpuSample,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
}

impl cosmic::Application for PcStats {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: ()) -> (Self, cosmic::app::Task<Message>) {
        Config::ensure_default();
        let config = Config::load();
        let prev_cpu = CpuSample::read();

        let app = Self {
            core,
            config,
            stats: None,
            prev_cpu,
        };
        (app, cosmic::app::Task::none())
    }

    fn update(&mut self, message: Message) -> cosmic::app::Task<Message> {
        match message {
            Message::Tick => {
                // Reload config each tick so edits take effect without restart
                self.config = Config::load();
                let (stats, new_cpu) = SystemStats::collect(
                    &self.prev_cpu,
                    &self.config.wireless.interface,
                    &self.config.custom,
                );
                self.stats = Some(stats);
                self.prev_cpu = new_cpu;
            }
        }
        cosmic::app::Task::none()
    }

    fn view(&self) -> cosmic::Element<'_, Message> {
        let text = self.format_panel_text();

        let label = widget::text(text)
            .size(13)
            .font(cosmic::font::Font::MONOSPACE)
            .wrapping(cosmic::iced::widget::text::Wrapping::None);

        let content = cosmic::iced::widget::container(label)
            .center_y(iced::Length::Shrink)
            .width(iced::Length::Shrink)
            .height(iced::Length::Shrink)
            .padding([4, 8]);

        self.core
            .applet
            .autosize_window(content)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        let interval_secs = self.config.general.interval.max(1);
        time::every(std::time::Duration::from_secs(interval_secs))
            .map(|_| Message::Tick)
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl PcStats {
    fn format_panel_text(&self) -> String {
        let stats = match &self.stats {
            Some(s) => s,
            None => return "loading...".into(),
        };

        let sep = &self.config.general.separator;
        let mut parts: Vec<String> = Vec::new();

        for module in &self.config.general.order {
            match module.as_str() {
                "cpu" => {
                    let text = self.config.cpu.format
                        .replace("{usage}", &format!("{:.0}", stats.cpu_usage));
                    parts.push(text);
                }
                "memory" => {
                    let text = self.config.memory.format
                        .replace("{used}", &format_mb(stats.mem.used_mb))
                        .replace("{total}", &format_mb(stats.mem.total_mb))
                        .replace("{available}", &format_mb(stats.mem.available_mb))
                        .replace("{percent}", &format!("{:.0}", stats.mem.percent));
                    parts.push(text);
                }
                "battery" => {
                    if let Some(bat) = &stats.bat {
                        let text = self.config.battery.format
                            .replace("{status}", &bat.status)
                            .replace("{percentage}", &format!("{:.0}", bat.percentage))
                            .replace("{remaining}", &bat.remaining);
                        parts.push(text);
                    }
                }
                "wireless" => {
                    if stats.wifi.connected {
                        let text = self.config.wireless.format_up
                            .replace("{ssid}", &stats.wifi.ssid)
                            .replace("{quality}", &stats.wifi.quality.to_string())
                            .replace("{ip}", &stats.wifi.ip);
                        parts.push(text);
                    } else {
                        parts.push(self.config.wireless.format_down.clone());
                    }
                }
                other if other.starts_with("custom.") => {
                    let name = &other["custom.".len()..];
                    if let Some(output) = stats.custom.get(name) {
                        let label = self.config.custom.get(name)
                            .map(|c| c.label.as_str())
                            .unwrap_or("");
                        if label.is_empty() {
                            parts.push(output.clone());
                        } else {
                            parts.push(format!("{label} {output}"));
                        }
                    }
                }
                other => {
                    parts.push(format!("[{other}?]"));
                }
            }
        }

        parts.join(sep)
    }
}

/// Format megabytes as human-readable (e.g., "3.2G" or "512M")
fn format_mb(mb: u64) -> String {
    if mb >= 1024 {
        format!("{:.1}G", mb as f64 / 1024.0)
    } else {
        format!("{mb}M")
    }
}

fn main() -> iced::Result {
    cosmic::applet::run::<PcStats>(())
}
