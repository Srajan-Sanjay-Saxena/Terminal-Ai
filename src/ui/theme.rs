use ratatui::style::Color;

/// A color palette for the UI. Selected from Settings › Theme.
#[derive(Clone, Copy)]
pub struct Theme {
    /// Shown in the Settings menu and the confirmation message.
    pub name: &'static str,
    /// The window background, painted behind everything.
    pub bg: Color,
    /// Primary text (message bodies, input).
    pub fg: Color,
    /// Borders, the input prompt, and the `›` markers.
    pub accent: Color,
    /// The "You" label on user messages.
    pub user: Color,
    /// System messages (confirmations, /help).
    pub system: Color,
    /// Hints, descriptions, and placeholder text.
    pub dim: Color,
    /// Text of the highlighted menu row (drawn on an `accent` background).
    pub highlight_fg: Color,
    /// The model name in the status bar.
    pub status: Color,
}

impl Theme {
    pub const DEFAULT: Theme = Theme {
        name: "Default",
        bg: Color::Rgb(16, 18, 28),
        fg: Color::Rgb(220, 222, 235),
        accent: Color::Rgb(120, 140, 255),
        user: Color::Rgb(90, 200, 255),
        system: Color::Rgb(120, 220, 140),
        dim: Color::Rgb(110, 115, 135),
        highlight_fg: Color::Rgb(16, 18, 28),
        status: Color::Rgb(240, 210, 120),
    };

    pub const OCEAN: Theme = Theme {
        name: "Ocean",
        bg: Color::Rgb(8, 22, 28),
        fg: Color::Rgb(205, 232, 240),
        accent: Color::Rgb(0, 185, 205),
        user: Color::Rgb(90, 205, 255),
        system: Color::Rgb(100, 225, 185),
        dim: Color::Rgb(80, 120, 130),
        highlight_fg: Color::Rgb(8, 22, 28),
        status: Color::Rgb(120, 205, 255),
    };

    pub const FOREST: Theme = Theme {
        name: "Forest",
        bg: Color::Rgb(14, 20, 12),
        fg: Color::Rgb(216, 226, 200),
        accent: Color::Rgb(110, 185, 90),
        user: Color::Rgb(180, 220, 110),
        system: Color::Rgb(130, 210, 125),
        dim: Color::Rgb(100, 115, 90),
        highlight_fg: Color::Rgb(14, 20, 12),
        status: Color::Rgb(210, 195, 115),
    };

    pub const SUNSET: Theme = Theme {
        name: "Sunset",
        bg: Color::Rgb(28, 18, 16),
        fg: Color::Rgb(242, 226, 212),
        accent: Color::Rgb(255, 145, 95),
        user: Color::Rgb(255, 190, 125),
        system: Color::Rgb(245, 205, 150),
        dim: Color::Rgb(140, 110, 100),
        highlight_fg: Color::Rgb(28, 18, 16),
        status: Color::Rgb(255, 175, 115),
    };

    pub const MONO: Theme = Theme {
        name: "Mono",
        bg: Color::Rgb(18, 18, 20),
        fg: Color::Rgb(225, 225, 228),
        accent: Color::Rgb(185, 185, 195),
        user: Color::Rgb(245, 245, 245),
        system: Color::Rgb(200, 200, 205),
        dim: Color::Rgb(110, 110, 115),
        highlight_fg: Color::Rgb(18, 18, 20),
        status: Color::Rgb(235, 235, 235),
    };
}

impl Default for Theme {
    fn default() -> Self {
        Theme::DEFAULT
    }
}
