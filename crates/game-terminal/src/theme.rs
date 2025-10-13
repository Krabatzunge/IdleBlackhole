use crossterm::style::Color;

// Particle appearance based on distance from black hole
pub const INNER_DISK_CHARS: &[char] = &[/*'█', '▓', '▒', '░',*/ '●', '◉', '◈', '◎'];
pub const MID_DISK_CHARS: &[char] = &['*', '✦', '✧', '⋆', '∗', '◦', '•'];
pub const OUTER_DISK_CHARS: &[char] = &['·', '˙', '`', '\'', '.', ','];

// Color gradient from hot (inner) to cool (outer)
pub const HOT_CORE_COLORS: &[Color] = &[
    Color::Rgb { r: 255, g: 255, b: 255 }, // White-hot
    Color::Rgb { r: 255, g: 240, b: 200 }, // Bright yellow-white
    Color::Rgb { r: 255, g: 220, b: 150 }, // Yellow
];
pub const WARM_INNER_COLORS: &[Color] = &[
    Color::Rgb { r: 255, g: 180, b: 100 }, // Orange-yellow
    Color::Rgb { r: 255, g: 140, b: 60 },  // Orange
    Color::Rgb { r: 255, g: 100, b: 80 },  // Red-orange
];
pub const MID_DISK_COLORS: &[Color] = &[
    Color::Rgb { r: 255, g: 60, b: 100 },  // Red-pink
    Color::Rgb { r: 200, g: 80, b: 180 },  // Magenta
    Color::Rgb { r: 150, g: 100, b: 220 }, // Purple
];
pub const OUTER_DISK_COLORS: &[Color] = &[
    Color::Rgb { r: 100, g: 120, b: 255 }, // Blue-purple
    Color::Rgb { r: 80, g: 140, b: 255 },  // Blue
    Color::Rgb { r: 60, g: 160, b: 255 },  // Cyan-blue
];

// Deep space theme colors
pub const TITLE_BG: Color = Color::Rgb {
    r: 20,
    g: 10,
    b: 40,
}; // Deep purple-black

pub const TITLE_TEXT: Color = Color::Rgb {
    r: 200,
    g: 180,
    b: 255,
}; // Soft purple-white

pub const TITLE_ACCENT: Color = Color::Rgb {
    r: 255,
    g: 200,
    b: 100,
}; // Golden accent

pub const SIDEBAR_BG: Color = Color::Rgb {
    r: 15,
    g: 18,
    b: 28,
}; // Very dark blue-black

pub const SIDEBAR_TEXT: Color = Color::Rgb {
    r: 180,
    g: 200,
    b: 230,
}; // Cool light blue-white

pub const SIDEBAR_HIGHLIGHT_BG: Color = Color::Rgb {
    r: 80,
    g: 60,
    b: 140,
}; // Deep purple

pub const SIDEBAR_HIGHLIGHT_TEXT: Color = Color::Rgb {
    r: 255,
    g: 240,
    b: 200,
}; // Warm white

pub const DIVIDER_COLOR: Color = Color::Rgb {
    r: 60,
    g: 40,
    b: 100,
}; // Subtle purple divider

pub const DIVIDER_GLOW: Color = Color::Rgb {
    r: 100,
    g: 80,
    b: 160,
}; // Brighter purple for glow effect

pub const STATUS_BG: Color = Color::Rgb {
    r: 18,
    g: 22,
    b: 35,
}; // Dark navy

pub const STATUS_TEXT: Color = Color::Rgb {
    r: 160,
    g: 180,
    b: 210,
}; // Muted blue-white

pub const STATUS_ACCENT: Color = Color::Rgb {
    r: 120,
    g: 200,
    b: 255,
}; // Bright cyan

pub const PLACEHOLDER_TEXT: Color = Color::Rgb {
    r: 100,
    g: 120,
    b: 160,
}; // Dim blue-gray

pub const CONTENT_BG: Color = Color::Rgb {
    r: 5,
    g: 8,
    b: 15,
}; // Nearly black with hint of blue (deep space)
