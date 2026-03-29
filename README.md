# pcstats

An i3status-inspired system monitor applet for the [COSMIC](https://github.com/pop-os/cosmic-epoch) desktop environment. Displays CPU, RAM, battery, wireless, and custom command output directly in your COSMIC panel -- fully configurable via a single TOML file.

```
CPU 12%  │  RAM 6.2G/15.5G  │  BAT 78%  │  W MyNetwork (85%)  │  DISK 142G
```

## Features

- **Built-in modules** -- CPU usage, memory, battery, wireless status
- **Custom commands** -- run any shell command and display its output in the panel
- **i3status-style config** -- familiar TOML format at `~/.config/pcstats/config.toml`
- **Live reload** -- edit the config, changes apply automatically (no restart needed)
- **Configurable format strings** -- use placeholders like `{usage}`, `{used}`, `{ssid}` etc.
- **Module ordering** -- show only what you want, in any order
- **Lightweight** -- reads directly from `/proc` filesystem, no heavy dependencies

## Installation

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (stable)
- COSMIC desktop environment (Pop!_OS or any distro running cosmic-epoch)
- `iwgetid` (usually part of `wireless-tools`) for Wi-Fi SSID detection

### Build & Install

```bash
git clone https://github.com/chaand-dev/pcstats.git
cd pcstats
cargo build --release
sudo cp target/release/pcstats /usr/bin/pcstats
sudo cp data/com.pcstats.desktop /usr/share/applications/com.pcstats.desktop
```

### Add to Panel

1. Open **Settings** > **Desktop** > **Panel**
2. Select your panel (top or bottom)
3. Go to **Applets**
4. Find **"PC Stats"** and add it

## Configuration

The config file is auto-created on first run at:

```
~/.config/pcstats/config.toml
```

### Example Config

```toml
[general]
interval = 2
separator = "  │  "
order = ["cpu", "memory", "battery", "wireless", "custom.disk", "custom.uptime"]

[cpu]
format = "CPU {usage}%"

[memory]
format = "RAM {used}/{total}"

[battery]
format = "{status} {percentage}%"

[wireless]
interface = "wlan0"
format_up = "W {ssid} ({quality}%)"
format_down = "W down"

[custom.disk]
command = "df -h / | awk 'NR==2{print $4}'"
label = "DISK"

[custom.uptime]
command = "uptime -p | sed 's/up //'"
label = "UP"
```

### Built-in Modules

| Module | Placeholders | Description |
|---|---|---|
| `cpu` | `{usage}` | CPU usage percentage (all cores averaged) |
| `memory` | `{used}`, `{total}`, `{available}`, `{percent}` | RAM usage from `/proc/meminfo` |
| `battery` | `{status}`, `{percentage}`, `{remaining}` | Battery via `battery` crate (status: CHR/BAT/FULL) |
| `wireless` | `{ssid}`, `{quality}`, `{ip}` | Wi-Fi info, uses `format_up`/`format_down` |

### Custom Commands

Run any shell command and display its output in the panel. Define a `[custom.<name>]` block and add `"custom.<name>"` to the `order` list.

```toml
order = ["cpu", "custom.temp", "custom.updates"]

[custom.temp]
command = "cat /sys/class/thermal/thermal_zone0/temp | awk '{printf \"%.0f°C\", $1/1000}'"
label = ""

[custom.updates]
command = "apt list --upgradable 2>/dev/null | tail -n +2 | wc -l"
label = "UPD"

[custom.kernel]
command = "uname -r"
label = "K"

[custom.volume]
command = "pactl get-sink-volume @DEFAULT_SINK@ | grep -oP '\\d+%' | head -1"
label = "VOL"
```

- `command` -- shell command executed via `sh -c` every tick
- `label` -- prefix text (empty string for no prefix, output only)

### General Settings

| Key | Default | Description |
|---|---|---|
| `interval` | `2` | Refresh interval in seconds |
| `separator` | `"  │  "` | Separator between modules |
| `order` | `["cpu", "memory", "battery", "wireless"]` | Module display order |

## Rebuilding After Changes

```bash
cd pcstats
cargo build --release
sudo cp target/release/pcstats /usr/bin/pcstats
```

Remove and re-add the applet from the panel to restart it.

## How It Works

- CPU usage is calculated by diffing `/proc/stat` samples between ticks
- Memory is read from `/proc/meminfo` (MemTotal - MemAvailable)
- Battery uses the [`battery`](https://crates.io/crates/battery) crate (UPower backend)
- Wireless quality comes from `/proc/net/wireless`, SSID from `iwgetid`
- The applet uses [`libcosmic`](https://github.com/pop-os/libcosmic) with `autosize_window` for dynamic panel sizing
- Config is reloaded every tick for live updates without restarting

## License

MIT
