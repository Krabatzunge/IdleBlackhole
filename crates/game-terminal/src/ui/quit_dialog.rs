use crossterm::{queue, style::{SetBackgroundColor, SetForegroundColor}};

use crate::layout::Layout;

use std::io::{self, StdoutLock};

pub fn render_quit_dialog(
        stdout: &mut StdoutLock,
        layout: &Layout,
    ) -> io::Result<()> {
        use crossterm::cursor::MoveTo;
        use crossterm::style::Color;
        use crate::theme::{TITLE_ACCENT, TITLE_TEXT, DIVIDER_GLOW};
        
        // Calculate dialog dimensions
        let dialog_width = 50u16;
        let dialog_height = 9u16;
        let dialog_x = layout.content_left + (layout.content_width.saturating_sub(dialog_width) / 2);
        let dialog_y = layout.content_top + (layout.content_height.saturating_sub(dialog_height) / 2);
        
        // Draw dialog box border with glow effect
        let border_color = DIVIDER_GLOW;
        let bg_color = Color::Rgb { r: 20, g: 25, b: 40 }; // Slightly lighter than content bg
        
        // Top border with glow
        queue!(
            stdout,
            MoveTo(dialog_x, dialog_y),
            SetForegroundColor(border_color),
            SetBackgroundColor(bg_color),
            crossterm::style::Print("╔"),
            crossterm::style::Print("═".repeat((dialog_width - 2) as usize)),
            crossterm::style::Print("╗"),
        )?;
        
        // Middle rows
        for i in 1..dialog_height - 1 {
            queue!(
                stdout,
                MoveTo(dialog_x, dialog_y + i),
                SetForegroundColor(border_color),
                SetBackgroundColor(bg_color),
                crossterm::style::Print("║"),
                SetForegroundColor(TITLE_TEXT),
                crossterm::style::Print(" ".repeat((dialog_width - 2) as usize)),
                SetForegroundColor(border_color),
                crossterm::style::Print("║"),
            )?;
        }
        
        // Bottom border
        queue!(
            stdout,
            MoveTo(dialog_x, dialog_y + dialog_height - 1),
            SetForegroundColor(border_color),
            SetBackgroundColor(bg_color),
            crossterm::style::Print("╚"),
            crossterm::style::Print("═".repeat((dialog_width - 2) as usize)),
            crossterm::style::Print("╝"),
        )?;
        
        // Title
        let title = " CONFIRM EXIT";
        let title_x = dialog_x + (dialog_width - title.len() as u16) / 2;
        queue!(
            stdout,
            MoveTo(title_x, dialog_y + 2),
            SetBackgroundColor(bg_color),
            SetForegroundColor(TITLE_ACCENT),
            crossterm::style::Print(title),
        )?;
        
        // Message
        let message = "Are you sure you want to quit?";
        let msg_x = dialog_x + (dialog_width - message.len() as u16) / 2;
        queue!(
            stdout,
            MoveTo(msg_x, dialog_y + 4),
            SetBackgroundColor(bg_color),
            SetForegroundColor(TITLE_TEXT),
            crossterm::style::Print(message),
        )?;
        
        // Buttons
        let button_y = dialog_y + 6;
        
        // Yes button [Y]
        let yes_x = dialog_x + (dialog_width / 2) - 15;
        queue!(
            stdout,
            MoveTo(yes_x, button_y),
            SetBackgroundColor(bg_color),
            SetForegroundColor(TITLE_ACCENT),
            crossterm::style::Print("[ "),
            SetForegroundColor(Color::Rgb { r: 255, g: 100, b: 100 }), // Red for danger
            crossterm::style::Print("Y"),
            SetForegroundColor(TITLE_ACCENT),
            crossterm::style::Print(" ]"),
            SetForegroundColor(TITLE_TEXT),
            crossterm::style::Print(" Yes"),
        )?;
        
        // No button [N]
        let no_x = dialog_x + (dialog_width / 2) + 5;
        queue!(
            stdout,
            MoveTo(no_x, button_y),
            SetBackgroundColor(bg_color),
            SetForegroundColor(TITLE_ACCENT),
            crossterm::style::Print("[ "),
            SetForegroundColor(Color::Rgb { r: 100, g: 255, b: 150 }), // Green for safe
            crossterm::style::Print("N"),
            SetForegroundColor(TITLE_ACCENT),
            crossterm::style::Print(" ]"),
            SetForegroundColor(TITLE_TEXT),
            crossterm::style::Print(" No"),
        )?;
        
        Ok(())
    }