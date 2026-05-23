use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "focus-tui")]
#[command(about = "A modern terminal-based focus and productivity app", long_about = None)]
pub struct Cli {
    #[arg(long, default_value = "25")]
    pub focus_minutes: Option<u32>,

    #[arg(long, default_value = "5")]
    pub short_break_minutes: Option<u32>,

    #[arg(long, default_value = "15")]
    pub long_break_minutes: Option<u32>,

    #[arg(long, default_value = "4")]
    pub sessions_until_long_break: Option<u32>,

    #[arg(long)]
    pub goal_hours: Option<f64>,

    #[arg(long, default_value = "nord")]
    pub theme: Option<String>,

    #[arg(long, short = 'd', help = "Print debug info and export stats")]
    pub debug: bool,

    #[arg(long, help = "Export session data to JSON file")]
    pub export: Option<String>,
}
