use crossterm::style::Color;

/// Represents a single terminal cell with all its display properties.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub character: char,
    pub fg_color: Color,
    pub bg_color: Color,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            character: ' ',
            fg_color: Color::Reset,
            bg_color: Color::Reset,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_default() {
        let cell = Cell::default();
        assert_eq!(cell.character, ' ');
        assert_eq!(cell.fg_color, Color::Reset);
        assert_eq!(cell.bg_color, Color::Reset);
    }

    #[test]
    fn test_cell_equality() {
        let cell1 = Cell {
            character: 'A',
            fg_color: Color::Red,
            bg_color: Color::Blue,
        };
        let cell2 = Cell {
            character: 'A',
            fg_color: Color::Red,
            bg_color: Color::Blue,
        };
        let cell3 = Cell {
            character: 'B',
            fg_color: Color::Red,
            bg_color: Color::Blue,
        };

        assert_eq!(cell1, cell2);
        assert_ne!(cell1, cell3);
    }
}
