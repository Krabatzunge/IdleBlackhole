use super::{Cell, FrameBuffer};
use crossterm::style::Color;

/// Draws a single character at the specified position.
pub fn draw_char(buffer: &mut FrameBuffer, x: u16, y: u16, ch: char, fg: Color, bg: Color) {
    buffer.set_cell(x, y, Cell {
        character: ch,
        fg_color: fg,
        bg_color: bg,
    });
}

/// Draws a string starting at the specified position.
pub fn draw_string(buffer: &mut FrameBuffer, x: u16, y: u16, text: &str, fg: Color, bg: Color) {
    for (i, ch) in text.chars().enumerate() {
        draw_char(buffer, x + i as u16, y, ch, fg, bg);
    }
}

/// Draws a filled rectangle with the specified character.
pub fn draw_rect(
    buffer: &mut FrameBuffer,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    ch: char,
    fg: Color,
    bg: Color,
) {
    for dy in 0..height {
        for dx in 0..width {
            draw_char(buffer, x + dx, y + dy, ch, fg, bg);
        }
    }
}

/// Draws a box border using Unicode box-drawing characters.
pub fn draw_box_border(
    buffer: &mut FrameBuffer,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    border_color: Color,
    bg_color: Color,
) {
    if width < 2 || height < 2 {
        return; // Can't draw a box smaller than 2x2
    }
    
    // Top
    draw_char(buffer, x, y, '╔', border_color, bg_color);
    for dx in 1..width - 1 {
        draw_char(buffer, x + dx, y, '═', border_color, bg_color);
    }
    draw_char(buffer, x + width - 1, y, '╗', border_color, bg_color);
    
    // Sides
    for dy in 1..height - 1 {
        draw_char(buffer, x, y + dy, '║', border_color, bg_color);
        draw_char(buffer, x + width - 1, y + dy, '║', border_color, bg_color);
    }
    
    // Bottom
    draw_char(buffer, x, y + height - 1, '╚', border_color, bg_color);
    for dx in 1..width - 1 {
        draw_char(buffer, x + dx, y + height - 1, '═', border_color, bg_color);
    }
    draw_char(buffer, x + width - 1, y + height - 1, '╝', border_color, bg_color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_draw_char() {
        let mut buffer = FrameBuffer::new(10, 10);
        draw_char(&mut buffer, 5, 5, 'X', Color::Red, Color::Blue);
        
        let cell = buffer.get_cell(5, 5).unwrap();
        assert_eq!(cell.character, 'X');
        assert_eq!(cell.fg_color, Color::Red);
        assert_eq!(cell.bg_color, Color::Blue);
    }

    #[test]
    fn test_draw_string() {
        let mut buffer = FrameBuffer::new(20, 10);
        draw_string(&mut buffer, 2, 3, "Hello", Color::White, Color::Black);
        
        assert_eq!(buffer.get_cell(2, 3).unwrap().character, 'H');
        assert_eq!(buffer.get_cell(3, 3).unwrap().character, 'e');
        assert_eq!(buffer.get_cell(4, 3).unwrap().character, 'l');
        assert_eq!(buffer.get_cell(5, 3).unwrap().character, 'l');
        assert_eq!(buffer.get_cell(6, 3).unwrap().character, 'o');
    }

    #[test]
    fn test_draw_rect() {
        let mut buffer = FrameBuffer::new(10, 10);
        draw_rect(&mut buffer, 2, 2, 4, 3, '#', Color::Green, Color::Reset);
        
        // Check corners
        assert_eq!(buffer.get_cell(2, 2).unwrap().character, '#');
        assert_eq!(buffer.get_cell(5, 2).unwrap().character, '#');
        assert_eq!(buffer.get_cell(2, 4).unwrap().character, '#');
        assert_eq!(buffer.get_cell(5, 4).unwrap().character, '#');
        
        // Check middle
        assert_eq!(buffer.get_cell(3, 3).unwrap().character, '#');
    }

    #[test]
    fn test_draw_box_border() {
        let mut buffer = FrameBuffer::new(10, 10);
        draw_box_border(&mut buffer, 1, 1, 6, 4, Color::White, Color::Reset);
        
        // Check corners
        assert_eq!(buffer.get_cell(1, 1).unwrap().character, '╔');
        assert_eq!(buffer.get_cell(6, 1).unwrap().character, '╗');
        assert_eq!(buffer.get_cell(1, 4).unwrap().character, '╚');
        assert_eq!(buffer.get_cell(6, 4).unwrap().character, '╝');
        
        // Check sides
        assert_eq!(buffer.get_cell(1, 2).unwrap().character, '║');
        assert_eq!(buffer.get_cell(6, 2).unwrap().character, '║');
        
        // Check top/bottom
        assert_eq!(buffer.get_cell(2, 1).unwrap().character, '═');
        assert_eq!(buffer.get_cell(2, 4).unwrap().character, '═');
    }
}
