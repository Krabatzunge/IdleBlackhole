use std::io;
use std::time::Duration;

use crate::layout::Layout;
use crate::rendering::{draw_rect, draw_string, FrameBuffer};
use crate::theme::*;
use crossterm::style::Color;

pub fn render_status_bar(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    _tick: u64,
    session_duration: Duration,
) -> io::Result<()> {
    // Fill status bar background
    draw_rect(
        buffer,
        0,
        layout.status_row,
        layout.width,
        1,
        ' ',
        STATUS_TEXT,
        STATUS_BG,
    );

    let mut x = 0;

    // Left side - controls
    draw_string(buffer, x, layout.status_row, " ↑↓", STATUS_ACCENT, STATUS_BG);
    x += 3;
    
    draw_string(buffer, x, layout.status_row, " Navigate  ", STATUS_TEXT, STATUS_BG);
    x += 11;
    
    draw_string(buffer, x, layout.status_row, "⏎", STATUS_ACCENT, STATUS_BG);
    x += 1;
    
    draw_string(buffer, x, layout.status_row, " Select  ", STATUS_TEXT, STATUS_BG);
    x += 9;
    
    draw_string(buffer, x, layout.status_row, "Q", STATUS_ACCENT, STATUS_BG);
    x += 1;
    
    draw_string(buffer, x, layout.status_row, " Quit", STATUS_TEXT, STATUS_BG);
    
    let left_content_len = 28;
    
    // Format session duration with smart display
    let total_secs = session_duration.as_secs();
    let duration_text = if total_secs < 60 {
        // Less than a minute: show seconds only
        format!("{}s", total_secs)
    } else if total_secs < 3600 {
        // Less than an hour: show m:s
        let mins = total_secs / 60;
        let secs = total_secs % 60;
        format!("{}m:{}s", mins, secs)
    } else if total_secs < 86400 {
        // Less than a day: show h:m
        let hours = total_secs / 3600;
        let mins = (total_secs % 3600) / 60;
        format!("{}h:{}m", hours, mins)
    } else {
        // Day or more: show d:h
        let days = total_secs / 86400;
        let hours = (total_secs % 86400) / 3600;
        format!("{}d:{}h", days, hours)
    };
    
    let current_time = chrono::Local::now().format("%H:%M").to_string();
    let clock_icon = "";
    let hourglass_icon = "";
    let session_print = format!(" {} {}  ", hourglass_icon, duration_text);
    let time_print = format!("{} {} ", clock_icon, &current_time);
    
    let right_widgets_len = session_print.len() + time_print.len();
    let right_start = if layout.width as usize > left_content_len + right_widgets_len + 2 {
        layout.width as usize - right_widgets_len - 1
    } else {
        left_content_len
    };

    // Right side - session duration and current time
    draw_string(
        buffer,
        right_start as u16,
        layout.status_row,
        &session_print,
        Color::Rgb { r: 150, g: 180, b: 255 },
        STATUS_BG,
    );
    
    draw_string(
        buffer,
        (right_start + session_print.len()) as u16,
        layout.status_row,
        &time_print,
        STATUS_ACCENT,
        STATUS_BG,
    );

    Ok(())
}
