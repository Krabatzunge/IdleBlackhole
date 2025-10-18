use crossterm::{cursor, queue, style::*};
use std::io::{self, StdoutLock};
use std::time::Duration;

use crate::layout::Layout;
use crate::theme::*;

pub fn render_status_bar(
    stdout: &mut StdoutLock<'_>,
    layout: &Layout,
    _tick: u64,
    session_duration: Duration,
) -> io::Result<()> {
    queue!(
        stdout,
        cursor::MoveTo(0, layout.status_row),
        SetBackgroundColor(STATUS_BG)
    )?;

    // Left side - controls
    queue!(
        stdout,
        SetForegroundColor(STATUS_ACCENT),
        Print(" ↑↓"),
        SetForegroundColor(STATUS_TEXT),
        Print(" Navigate  "),
        SetForegroundColor(STATUS_ACCENT),
        Print("⏎"),
        SetForegroundColor(STATUS_TEXT),
        Print(" Select  "),
        SetForegroundColor(STATUS_ACCENT),
        Print("Q"),
        SetForegroundColor(STATUS_TEXT),
        Print(" Quit")
    )?;

        // Calculate position for right side info
    let left_content_len = 28; // Approximate length of left content
    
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

    // Fill middle with spaces
    if right_start > left_content_len {
        let spaces = right_start - left_content_len;
        queue!(stdout, Print(" ".repeat(spaces)))?;
    }

    // Right side - session duration and current time
    queue!(
        stdout,
        SetForegroundColor(Color::Rgb { r: 150, g: 180, b: 255 }),
        Print(&session_print),
        SetForegroundColor(STATUS_ACCENT),
        Print(&time_print),
    )?;

    // Fill remaining space
    let used = right_start + right_widgets_len;
    if used < layout.width as usize {
        queue!(stdout, Print(" ".repeat(layout.width as usize - used)))?;
    }

    queue!(stdout, ResetColor)
}
