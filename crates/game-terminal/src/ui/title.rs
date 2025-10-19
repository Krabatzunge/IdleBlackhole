use std::io;

use crate::layout::Layout;
use crate::rendering::{draw_rect, draw_string, FrameBuffer};
use crate::theme::*;
use crossterm::style::Color;

pub fn render_title(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    active_label: &str,
) -> io::Result<()> {
    // Fill title bar background
    draw_rect(buffer, 0, 0, layout.width, 1, ' ', TITLE_TEXT, TITLE_BG);

    // Create stylized title with decorative elements
    let mut x = 0;
    
    // ◉ symbol
    draw_string(buffer, x, 0, " ◉ ", TITLE_ACCENT, TITLE_BG);
    x += 3;
    
    // "IDLE BLACKHOLE"
    draw_string(buffer, x, 0, "IDLE BLACKHOLE", TITLE_TEXT, TITLE_BG);
    x += 14;
    
    // ▸ divider
    draw_string(buffer, x, 0, " ▸ ", DIVIDER_GLOW, TITLE_BG);
    x += 3;
    
    // Active label
    draw_string(buffer, x, 0, active_label, TITLE_ACCENT, TITLE_BG);
    x += active_label.len() as u16;

    // Add subtle star pattern in remaining space
    if x < layout.width {
        let mut pattern = String::new();
        for i in 0..(layout.width - x) {
            if i % 12 == 0 {
                pattern.push('·');
            } else if i % 8 == 0 {
                pattern.push('˙');
            } else {
                pattern.push(' ');
            }
        }
        
        draw_string(
            buffer,
            x,
            0,
            &pattern,
            Color::Rgb { r: 60, g: 50, b: 90 },
            TITLE_BG
        );
    }

    Ok(())
}
