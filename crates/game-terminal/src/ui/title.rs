use crossterm::{cursor, queue, style::*};
use std::io::{self, StdoutLock};

use crate::layout::Layout;
use crate::theme::*;

pub fn render_title(
    stdout: &mut StdoutLock<'_>,
    layout: &Layout,
    active_label: &str,
) -> io::Result<()> {
    // Create stylized title with decorative elements
    queue!(
        stdout,
        cursor::MoveTo(0, 0),
        SetBackgroundColor(TITLE_BG),
        SetForegroundColor(TITLE_ACCENT),
        Print(" ◉ "),
        SetForegroundColor(TITLE_TEXT),
        Print("IDLE BLACKHOLE"),
        SetForegroundColor(DIVIDER_GLOW),
        Print(" ▸ "),
        SetForegroundColor(TITLE_ACCENT),
        Print(active_label)
    )?;

    // Calculate remaining space and fill with decorative pattern
    let used_width = 3 + 14 + 3 + active_label.len(); // spaces + text lengths
    if used_width < layout.width as usize {
        let remaining = layout.width as usize - used_width;

        // Add subtle star pattern in remaining space
        let mut pattern = String::new();
        for i in 0..remaining {
            if i % 12 == 0 {
                pattern.push('·');
            } else if i % 8 == 0 {
                pattern.push('˙');
            } else {
                pattern.push(' ');
            }
        }

        queue!(
            stdout,
            SetForegroundColor(Color::Rgb { r: 60, g: 50, b: 90 }),
            Print(pattern)
        )?;
    }

    queue!(stdout, ResetColor)
}
