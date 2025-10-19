use crate::input::{ClickHandler, GameAction};
use crate::layout::Layout;
use crate::rendering::{draw_box_border, draw_rect, draw_string, FrameBuffer};
use crate::theme::{DIVIDER_GLOW, TITLE_ACCENT, TITLE_TEXT};
use crossterm::style::Color;
use std::io;

pub fn render_quit_dialog(
    buffer: &mut FrameBuffer,
    click_handler: &mut ClickHandler,
    layout: &Layout,
) -> io::Result<()> {
    // Calculate dialog dimensions
    let dialog_width = 50u16;
    let dialog_height = 9u16;
    let dialog_x = layout.content_left + (layout.content_width.saturating_sub(dialog_width) / 2);
    let dialog_y = layout.content_top + (layout.content_height.saturating_sub(dialog_height) / 2);
    
    // Dialog colors
    let border_color = DIVIDER_GLOW;
    let bg_color = Color::Rgb { r: 20, g: 25, b: 40 }; // Slightly lighter than content bg
    
    // Fill dialog background
    draw_rect(
        buffer,
        dialog_x + 1,
        dialog_y + 1,
        dialog_width - 2,
        dialog_height - 2,
        ' ',
        TITLE_TEXT,
        bg_color,
    );
    
    // Draw border
    draw_box_border(
        buffer,
        dialog_x,
        dialog_y,
        dialog_width,
        dialog_height,
        border_color,
        bg_color,
    );
    
    // Title
    let title = " CONFIRM EXIT";
    let title_x = dialog_x + (dialog_width - title.len() as u16) / 2;
    draw_string(buffer, title_x, dialog_y + 2, title, TITLE_ACCENT, bg_color);
    
    // Message
    let message = "Are you sure you want to quit?";
    let msg_x = dialog_x + (dialog_width - message.len() as u16) / 2;
    draw_string(buffer, msg_x, dialog_y + 4, message, TITLE_TEXT, bg_color);
    
    // Buttons
    let button_y = dialog_y + 6;
    
    // Yes button [Y]
    let yes_x = dialog_x + (dialog_width / 2) - 15;
    let yes_button_width = 9; // "[ Y ] Yes"
    
    // Register Yes button click region
    click_handler.register_click(
        yes_x,
        button_y,
        yes_button_width,
        1,
        GameAction::ConfirmQuit,
    );
    
    draw_string(buffer, yes_x, button_y, "[ ", TITLE_ACCENT, bg_color);
    draw_string(
        buffer,
        yes_x + 2,
        button_y,
        "Y",
        Color::Rgb { r: 255, g: 100, b: 100 }, // Red for danger
        bg_color,
    );
    draw_string(buffer, yes_x + 3, button_y, " ]", TITLE_ACCENT, bg_color);
    draw_string(buffer, yes_x + 5, button_y, " Yes", TITLE_TEXT, bg_color);
    
    // No button [N]
    let no_x = dialog_x + (dialog_width / 2) + 5;
    let no_button_width = 8; // "[ N ] No"
    
    // Register No button click region
    click_handler.register_click(
        no_x,
        button_y,
        no_button_width,
        1,
        GameAction::CancelQuit,
    );
    
    draw_string(buffer, no_x, button_y, "[ ", TITLE_ACCENT, bg_color);
    draw_string(
        buffer,
        yes_x + 2,
        button_y,
        "Y",
        Color::Rgb { r: 255, g: 100, b: 100 }, // Red for danger
        bg_color,
    );
    draw_string(buffer, yes_x + 3, button_y, " ]", TITLE_ACCENT, bg_color);
    draw_string(buffer, yes_x + 5, button_y, " Yes", TITLE_TEXT, bg_color);
    
    // No button [N]
    let no_x = dialog_x + (dialog_width / 2) + 5;
    draw_string(buffer, no_x, button_y, "[ ", TITLE_ACCENT, bg_color);
    draw_string(
        buffer,
        no_x + 2,
        button_y,
        "N",
        Color::Rgb { r: 100, g: 255, b: 150 }, // Green for safe
        bg_color,
    );
    draw_string(buffer, no_x + 3, button_y, " ]", TITLE_ACCENT, bg_color);
    draw_string(buffer, no_x + 5, button_y, " No", TITLE_TEXT, bg_color);
    
    Ok(())
}
