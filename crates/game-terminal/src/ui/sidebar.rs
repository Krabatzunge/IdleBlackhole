use crossterm::{cursor, queue, style::*};
use std::io::{self, StdoutLock};

use crate::layout::Layout;
use crate::theme::*;
use crate::view::MenuItem;

pub fn render_sidebar(
    stdout: &mut StdoutLock<'_>,
    layout: &Layout,
    menu_items: &[MenuItem],
    selected_index: usize,
) -> io::Result<()> {
    let content_bottom = layout.status_row;

    // Fill sidebar background
    for y in layout.content_top..content_bottom {
        queue!(
            stdout,
            cursor::MoveTo(0, y),
            SetBackgroundColor(SIDEBAR_BG),
            Print(" ".repeat(layout.sidebar_width as usize))
        )?;
    }

    // Render menu items with improved styling
    for (idx, item) in menu_items.iter().enumerate() {
        let row = layout.content_top.saturating_add(1 + (idx as u16) * 2);
        if row >= content_bottom {
            break;
        }

        let available_width = layout.sidebar_width.saturating_sub(4) as usize;

        if idx == selected_index {
            // Selected item - highlighted with icon
            let icon = " ▶";
            let label = if available_width > 2 {
                format!(" {:<width$}", item.label, width = available_width - 5)
            } else {
                item.label.to_string()
            };

            queue!(
                stdout,
                cursor::MoveTo(1, row),
                SetForegroundColor(SIDEBAR_HIGHLIGHT_BG),
                Print(''),
                SetBackgroundColor(SIDEBAR_HIGHLIGHT_BG),
                SetForegroundColor(TITLE_ACCENT),
                Print(icon),
                SetForegroundColor(SIDEBAR_HIGHLIGHT_TEXT),
                Print(label),
                SetBackgroundColor(SIDEBAR_BG),
                SetForegroundColor(SIDEBAR_HIGHLIGHT_BG),
                Print(''),
                ResetColor
            )?;
        } else {
            // Unselected item
            let label = if available_width > 0 {
                format!(
                    "  {:<width$}",
                    item.label,
                    width = available_width.saturating_sub(2)
                )
            } else {
                item.label.to_string()
            };

            queue!(
                stdout,
                cursor::MoveTo(1, row),
                SetBackgroundColor(SIDEBAR_BG),
                SetForegroundColor(SIDEBAR_TEXT),
                Print(label),
                ResetColor
            )?;
        }
    }

    // Render divider with subtle glow effect at selected item level
    for y in layout.content_top..content_bottom {
        let selected_row = layout
            .content_top
            .saturating_add(1 + (selected_index as u16) * 2);
        let distance_from_selected = (y as i16 - selected_row as i16).abs();

        let divider_color = if distance_from_selected == 0 {
            DIVIDER_GLOW
        } else if distance_from_selected == 1 {
            Color::Rgb {
                r: 80,
                g: 60,
                b: 130,
            }
        } else {
            DIVIDER_COLOR
        };

        queue!(
            stdout,
            cursor::MoveTo(layout.sidebar_width, y),
            SetBackgroundColor(SIDEBAR_BG),
            SetForegroundColor(divider_color),
            Print("│"),
            ResetColor
        )?;
    }

    queue!(stdout, ResetColor)
}
