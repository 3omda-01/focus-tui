use ratatui::style::Color;

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: &'static str,
    pub bg: Color,
    pub fg: Color,
    pub accent: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub muted: Color,
    pub highlight: Color,
    pub surface: Color,
}

pub const NORD: Theme = Theme {
    name: "Nord",
    bg: Color::Rgb(46, 52, 64),
    fg: Color::Rgb(236, 239, 244),
    accent: Color::Rgb(136, 192, 208),
    success: Color::Rgb(163, 190, 140),
    warning: Color::Rgb(235, 203, 139),
    error: Color::Rgb(191, 97, 106),
    muted: Color::Rgb(76, 86, 106),
    highlight: Color::Rgb(143, 188, 187),
    surface: Color::Rgb(59, 66, 82),
};

pub const DRACULA: Theme = Theme {
    name: "Dracula",
    bg: Color::Rgb(40, 42, 54),
    fg: Color::Rgb(248, 248, 242),
    accent: Color::Rgb(189, 147, 249),
    success: Color::Rgb(80, 250, 123),
    warning: Color::Rgb(241, 250, 140),
    error: Color::Rgb(255, 85, 85),
    muted: Color::Rgb(98, 114, 164),
    highlight: Color::Rgb(139, 233, 253),
    surface: Color::Rgb(68, 71, 90),
};

pub const CATPPUCCIN: Theme = Theme {
    name: "Catppuccin",
    bg: Color::Rgb(30, 30, 46),
    fg: Color::Rgb(205, 214, 244),
    accent: Color::Rgb(203, 166, 247),
    success: Color::Rgb(166, 227, 161),
    warning: Color::Rgb(249, 226, 175),
    error: Color::Rgb(243, 139, 168),
    muted: Color::Rgb(69, 71, 90),
    highlight: Color::Rgb(137, 180, 250),
    surface: Color::Rgb(49, 50, 68),
};

pub const MONOKAI: Theme = Theme {
    name: "Monokai",
    bg: Color::Rgb(39, 40, 34),
    fg: Color::Rgb(248, 248, 242),
    accent: Color::Rgb(166, 226, 46),
    success: Color::Rgb(80, 250, 123),
    warning: Color::Rgb(230, 219, 116),
    error: Color::Rgb(249, 38, 114),
    muted: Color::Rgb(117, 113, 94),
    highlight: Color::Rgb(102, 217, 239),
    surface: Color::Rgb(59, 58, 50),
};

pub const KITTY: Theme = Theme {
    name: "Kitty",
    bg: Color::Reset,
    fg: Color::Reset,
    accent: Color::Cyan,
    success: Color::Green,
    warning: Color::Yellow,
    error: Color::Red,
    muted: Color::DarkGray,
    highlight: Color::Blue,
    surface: Color::Reset,
};

pub fn get_theme(name: &str) -> &Theme {
    match name.to_lowercase().as_str() {
        "dracula" => &DRACULA,
        "catppuccin" => &CATPPUCCIN,
        "monokai" => &MONOKAI,
        "kitty" => &KITTY,
        _ => &NORD,
    }
}
