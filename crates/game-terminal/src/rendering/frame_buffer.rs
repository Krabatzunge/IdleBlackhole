use super::Cell;

/// 2D buffer representing the entire terminal screen.
#[derive(Clone)]
pub struct FrameBuffer {
    cells: Vec<Vec<Cell>>,  // [row][col]
    width: u16,
    height: u16,
}

impl FrameBuffer {
    /// Creates a new FrameBuffer with the specified dimensions.
    pub fn new(width: u16, height: u16) -> Self {
        let cells = vec![vec![Cell::default(); width as usize]; height as usize];
        Self { cells, width, height }
    }
    
    /// Resizes the buffer to new dimensions, clearing all content.
    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        self.cells = vec![vec![Cell::default(); width as usize]; height as usize];
    }
    
    /// Sets a cell at the specified position. Bounds-checked.
    pub fn set_cell(&mut self, x: u16, y: u16, cell: Cell) {
        if x < self.width && y < self.height {
            self.cells[y as usize][x as usize] = cell;
        }
    }
    
    /// Gets a cell at the specified position. Returns None if out of bounds.
    pub fn get_cell(&self, x: u16, y: u16) -> Option<&Cell> {
        if x < self.width && y < self.height {
            Some(&self.cells[y as usize][x as usize])
        } else {
            None
        }
    }
    
    /// Clears the buffer by resetting all cells to default.
    pub fn clear(&mut self) {
        for row in &mut self.cells {
            for cell in row {
                *cell = Cell::default();
            }
        }
    }
    
    /// Gets the width of the buffer.
    pub fn width(&self) -> u16 {
        self.width
    }
    
    /// Gets the height of the buffer.
    pub fn height(&self) -> u16 {
        self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::style::Color;

    #[test]
    fn test_new_buffer() {
        let buffer = FrameBuffer::new(80, 24);
        assert_eq!(buffer.width(), 80);
        assert_eq!(buffer.height(), 24);
        
        // Check all cells are default
        for y in 0..24 {
            for x in 0..80 {
                let cell = buffer.get_cell(x, y).unwrap();
                assert_eq!(*cell, Cell::default());
            }
        }
    }

    #[test]
    fn test_set_get_cell() {
        let mut buffer = FrameBuffer::new(10, 10);
        let test_cell = Cell {
            character: 'X',
            fg_color: Color::Red,
            bg_color: Color::Blue,
        };
        
        buffer.set_cell(5, 5, test_cell);
        let retrieved = buffer.get_cell(5, 5).unwrap();
        assert_eq!(*retrieved, test_cell);
    }

    #[test]
    fn test_bounds_checking() {
        let mut buffer = FrameBuffer::new(10, 10);
        let test_cell = Cell {
            character: 'X',
            fg_color: Color::Red,
            bg_color: Color::Blue,
        };
        
        // Out of bounds set should not panic
        buffer.set_cell(100, 100, test_cell);
        
        // Out of bounds get should return None
        assert!(buffer.get_cell(100, 100).is_none());
    }

    #[test]
    fn test_clear() {
        let mut buffer = FrameBuffer::new(10, 10);
        let test_cell = Cell {
            character: 'X',
            fg_color: Color::Red,
            bg_color: Color::Blue,
        };
        
        // Set some cells
        buffer.set_cell(5, 5, test_cell);
        buffer.set_cell(3, 3, test_cell);
        
        // Clear
        buffer.clear();
        
        // Check all cells are default
        for y in 0..10 {
            for x in 0..10 {
                let cell = buffer.get_cell(x, y).unwrap();
                assert_eq!(*cell, Cell::default());
            }
        }
    }

    #[test]
    fn test_resize() {
        let mut buffer = FrameBuffer::new(10, 10);
        buffer.resize(20, 30);
        
        assert_eq!(buffer.width(), 20);
        assert_eq!(buffer.height(), 30);
        
        // Check all cells are default after resize
        for y in 0..30 {
            for x in 0..20 {
                let cell = buffer.get_cell(x, y).unwrap();
                assert_eq!(*cell, Cell::default());
            }
        }
    }
}
