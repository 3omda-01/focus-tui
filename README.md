# Focus TUI

A modern terminal-based focus and productivity app built with Rust, Ratatui, and Crossterm. Implements the Pomodoro technique with a daily goal system, persistent tracking, and a modular plugin architecture.
##Screenshots
<img width="1311" height="689" alt="image" src="https://github.com/user-attachments/assets/f66823a2-2007-4950-923d-ac47b6f89792" />
<img width="1318" height="681" alt="image" src="https://github.com/user-attachments/assets/fb77745b-047f-4582-9ac2-8795c09d826b" />
<img width="1325" height="696" alt="image" src="https://github.com/user-attachments/assets/e575bccb-d9d4-4848-8762-b13b8f11e306" />

## Features

- **Pomodoro Timer** — configurable focus/break durations, pause/resume with wall-clock accuracy
- **Daily Goal System** — predict your study hours, watch progress fill in real-time
- **Session Tracking** — focus sessions, streaks, all-time stats persisted to JSON
- **Task Management** — add/toggle tasks from the dashboard, auto-saved
- **4 Screens** — Dashboard, Timer, Stats, Settings (Tab to navigate)
- **5 Themes** — Nord, Dracula, Catppuccin, Monokai, Kitty (terminal defaults)
- **Plugin Modules** — Tasks, Habits, Notes framework ready for extension
- **Analytics** — productivity score, weekly bars, streak tracking, session history
- **Export** — `--export` flag dumps all data to JSON

## Installation

```bash
git clone https://github.com/3omda-01/focus-tui.git
cd focus-tui
cargo run --release
```

Requires Rust 1.70+.

## Usage

### Keyboard shortcuts

| Key | Action |
|-----|--------|
| `Tab` | Cycle screens |
| `Space` | Start / Pause / Resume timer |
| `A` | Add task |
| `1`–`9` | Toggle task completion |
| `G` | Set daily goal |
| `S` | Stop timer |
| `R` | Reset timer |
| `T` | Cycle theme (on Settings screen) |
| `+` / `-` | Adjust focus duration (on Settings screen) |
| `Q` | Quit |

### CLI

```bash
focus-tui --focus-minutes 30 --goal-hours 6 --theme dracula
focus-tui --export stats.json
focus-tui --debug
```

| Flag | Description |
|------|-------------|
| `--focus-minutes` | Focus session length (default: 25) |
| `--short-break-minutes` | Short break length (default: 5) |
| `--long-break-minutes` | Long break length (default: 15) |
| `--sessions-until-long-break` | Sessions before long break (default: 4) |
| `--goal-hours` | Daily predicted hours |
| `--theme` | Theme name (nord/dracula/catppuccin/monokai/kitty) |
| `--export <path>` | Export session data to JSON |
| `--debug` | Print debug info and exit |

## Architecture

```
src/
├── main.rs              # Entry point, CLI parsing, TUI init
├── app.rs               # App state, event loop, screen routing
├── cli.rs               # Clap CLI argument definitions
├── config.rs            # TOML config loader/saver
├── models/              # Data models (Session, Settings, DailyGoal)
├── timer/               # Pomodoro timer engine with wall-clock accuracy
├── progress/            # Daily goal progress calculation
├── storage/             # Persistent JSON storage with backward compat
├── modules/             # Plugin system (Tasks, Habits, Notes)
├── analytics/           # Streaks, productivity scores, weekly stats
├── tui/                 # Ratatui layout, widgets, screens
│   └── screens/         # Dashboard, Timer, Stats, Settings, TaskInput
└── utils/               # Format helpers, theme definitions
```

## Configuration

Config file: `~/.config/focus-tui/config.toml`  
Data file: `~/.local/share/focus-tui/data.json`

```toml
[timer]
focus_minutes = 25
short_break_minutes = 5
long_break_minutes = 15
sessions_until_long_break = 4
auto_start_breaks = false
auto_start_focus = false

theme = "nord"
notifications = true
sound_enabled = false
```

## Themes

- **Nord** — cool arctic blues
- **Dracula** — dark purple with neon accents
- **Catppuccin** — soft pastel dark
- **Monokai** — vibrant saturated
- **Kitty** — uses your terminal's default colors

Cycle with `T` on the Settings screen.
