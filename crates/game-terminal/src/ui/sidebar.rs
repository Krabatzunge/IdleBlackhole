use std::io;

use crate::input::{ClickHandler, GameAction};
use crate::layout::Layout;
use crate::rendering::{draw_char, draw_rect, draw_string, FrameBuffer};
use crate::theme::*;
use crate::typo::{LEFT_ROUND_BORDER, RIGHT_ROUND_BORDER};
use crate::view::MenuItem;
use crossterm::style::Color;

pub fn render_sidebar(
    buffer: &mut FrameBuffer,
    click_handler: &mut ClickHandler,
    layout: &Layout,
    menu_items: &[MenuItem],
    selected_index: usize,
) -> io::Result<()> {
    let content_bottom = layout.status_row;

    // Fill sidebar background
    draw_rect(
        buffer,
        0,
        layout.content_top,
        layout.sidebar_width,
        content_bottom - layout.content_top,
        ' ',
        SIDEBAR_TEXT,
        SIDEBAR_BG,
    );

    // Render menu items with improved styling
    for (idx, item) in menu_items.iter().enumerate() {
        let row = layout.content_top.saturating_add(1 + (idx as u16) * 2);
        if row >= content_bottom {
            break;
        }

        let available_width = layout.sidebar_width.saturating_sub(4) as usize;

        // Register clickable region for this menu item (2 rows tall for better UX)
        click_handler.register_click(
            1,                          // x: start at sidebar edge
            row,                        // y: menu item row
            layout.sidebar_width - 1,   // width: full sidebar minus divider
            2,                          // height: 2 rows (menu item + spacing)
            GameAction::SelectMenuItem(idx),
        );

        if idx == selected_index {
            // Selected item - highlighted with icon
            let icon = " ▶";
            let label = if available_width > 2 {
                format!(" {:<width$}", item.label, width = available_width - 5)
            } else {
                item.label.to_string()
            };

            // Left edge character
            draw_string(buffer, 1, row, LEFT_ROUND_BORDER, SIDEBAR_HIGHLIGHT_BG, SIDEBAR_BG);
            
            // Icon
            draw_string(buffer, 2, row, icon, TITLE_ACCENT, SIDEBAR_HIGHLIGHT_BG);
            
            // Label
            draw_string(buffer, 4, row, &label, SIDEBAR_HIGHLIGHT_TEXT, SIDEBAR_HIGHLIGHT_BG);
            
            // Right edge character
            let right_x = 4 + label.len() as u16;
            if right_x < layout.sidebar_width {
                draw_string(buffer, right_x, row, RIGHT_ROUND_BORDER, SIDEBAR_HIGHLIGHT_BG, SIDEBAR_BG);
            }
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

            draw_string(buffer, 1, row, &label, SIDEBAR_TEXT, SIDEBAR_BG);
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

        draw_char(buffer, layout.sidebar_width, y, '│', divider_color, SIDEBAR_BG);
    }

    Ok(())
}
