use super::FrameBuffer;
use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
};
use std::io::{self, StdoutLock, Write};

/// Manages frame buffers and differential rendering.
pub struct BufferedRenderer {
    current_frame: FrameBuffer,
    previous_frame: Option<FrameBuffer>,
    pub terminal_width: u16,
    pub terminal_height: u16,
}

impl BufferedRenderer {
    /// Creates a new BufferedRenderer with the specified terminal dimensions.
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            current_frame: FrameBuffer::new(width, height),
            previous_frame: None,
            terminal_width: width,
            terminal_height: height,
        }
    }
    
    /// Resizes the renderer to new terminal dimensions.
    /// Forces a full redraw on next flush.
    pub fn resize(&mut self, width: u16, height: u16) {
        self.terminal_width = width;
        self.terminal_height = height;
        self.current_frame.resize(width, height);
        self.previous_frame = None; // Force full redraw after resize
    }
    
    /// Gets a mutable reference to the current frame buffer for drawing.
    pub fn get_current_frame_mut(&mut self) -> &mut FrameBuffer {
        &mut self.current_frame
    }
    
    /// Flushes the buffer by comparing with the previous frame and rendering only changes.
    pub fn flush(&mut self, stdout: &mut StdoutLock<'_>) -> io::Result<()> {
        // Compare and render differences
        self.render_diff(stdout)?;
        
        // Swap buffers
        self.previous_frame = Some(self.current_frame.clone());
        
        // Clear current frame for next render
        self.current_frame.clear();
        
        stdout.flush()
    }
    
    /// Renders only the cells that changed between frames.
    fn render_diff(&self, stdout: &mut StdoutLock<'_>) -> io::Result<()> {
        let mut last_fg = Color::Reset;
        let mut last_bg = Color::Reset;
        
        for y in 0..self.terminal_height {
            for x in 0..self.terminal_width {
                let current_cell = self.current_frame.get_cell(x, y).unwrap();
                
                // Check if this cell changed from previous frame
                let needs_update = if let Some(ref prev) = self.previous_frame {
                    prev.get_cell(x, y) != Some(current_cell)
                } else {
                    true // First frame, draw everything
                };
                
                if needs_update {
                    queue!(stdout, MoveTo(x, y))?;
                    
                    // Only update colors if they changed
                    if current_cell.fg_color != last_fg {
                        queue!(stdout, SetForegroundColor(current_cell.fg_color))?;
                        last_fg = current_cell.fg_color;
                    }
                    
                    if current_cell.bg_color != last_bg {
                        queue!(stdout, SetBackgroundColor(current_cell.bg_color))?;
                        last_bg = current_cell.bg_color;
                    }
                    
                    queue!(stdout, Print(current_cell.character))?;
                }
            }
        }
        
        queue!(stdout, ResetColor)?;
        Ok(())
    }
}
