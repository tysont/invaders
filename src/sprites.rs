//! ABOUTME: ASCII art constants for all game entity sprites.
//! ABOUTME: Each sprite is a slice of string slices representing rows of the sprite.

use ratatui::style::Color;

pub struct SpriteInfo {
    pub lines: &'static [&'static str],
    pub color: Color,
}

pub const PLAYER: SpriteInfo = SpriteInfo {
    lines: &[
        "  △  ",
        " ╱║╲ ",
        "╱═══╲",
    ],
    color: Color::Green,
};

pub const GRUNT: SpriteInfo = SpriteInfo {
    lines: &[
        " {@@} ",
        " /\"\"\\",
        "  \\/  ",
    ],
    color: Color::Magenta,
};

pub const ZIGZAG: SpriteInfo = SpriteInfo {
    lines: &[
        "~<◇>~",
        " ╲╱╲╱",
    ],
    color: Color::Cyan,
};

pub const TANK: SpriteInfo = SpriteInfo {
    lines: &[
        "╔════╗",
        "║◉◉◉◉║",
        "╚════╝",
    ],
    color: Color::Red,
};

pub const DIVER: SpriteInfo = SpriteInfo {
    lines: &[
        " ◥▼◤ ",
        "  ▽  ",
    ],
    color: Color::Yellow,
};

pub const SPAWNER: SpriteInfo = SpriteInfo {
    lines: &[
        " ⟨✦⟩ ",
        " /⊕\\ ",
        " ⟨✦⟩ ",
    ],
    color: Color::Blue,
};

pub const BOSS: &[SpriteInfo] = &[
    // Phase 1: healthy
    SpriteInfo {
        lines: &[
            " ╔══════════╗ ",
            "╔╣ ◉      ◉ ╠╗",
            "║╚════╤╤════╝║",
            "╚═╗ ▼▼▼▼ ╔═╝",
            "  ╚══════╝  ",
        ],
        color: Color::Cyan,
    },
    // Phase 2: damaged
    SpriteInfo {
        lines: &[
            " ╔══════════╗ ",
            "╔╣ ◉      ◉ ╠╗",
            "║╚════╤╤════╝║",
            "╚═╗ ▼▼▼▼ ╔═╝",
            "  ╚══════╝  ",
        ],
        color: Color::Yellow,
    },
    // Phase 3: critical
    SpriteInfo {
        lines: &[
            " ╔══════════╗ ",
            "╔╣ ◉      ◉ ╠╗",
            "║╚════╤╤════╝║",
            "╚═╗ ▼▼▼▼ ╔═╝",
            "  ╚══════╝  ",
        ],
        color: Color::Red,
    },
];

pub const BULLET_UP: &str = "│";
pub const BULLET_DOWN: &str = "•";
pub const LASER_UP: &str = "┃";
pub const POWERUP_SHIELD: &str = "🛡";
pub const POWERUP_SPREAD: &str = "⇶";
pub const POWERUP_RAPID: &str = "⚡";
pub const POWERUP_LASER: &str = "▰";
pub const POWERUP_LIFE: &str = "♥";
pub const POWERUP_SCORE: &str = "★";

/// Returns the width of a sprite in terminal columns.
pub fn sprite_width(info: &SpriteInfo) -> u16 {
    info.lines
        .iter()
        .map(|l| l.chars().count() as u16)
        .max()
        .unwrap_or(0)
}

/// Returns the height of a sprite in terminal rows.
pub fn sprite_height(info: &SpriteInfo) -> u16 {
    info.lines.len() as u16
}
