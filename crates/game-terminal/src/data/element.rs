/// Chemistry element definitions
use crossterm::style::Color;
use crate::state::big_number::BigNumber;
use crate::state::game_state::GameState;

/// Element identifiers
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementType {
    Hydrogen,
    Helium,
    Carbon,
    Nitrogen,
    Oxygen,
    Neon,
    Magnesium,
    Silicon,
    Sulfur,
    Iron,
}

impl ElementType {
    /// Get the chemical symbol (e.g., "H", "He", "C")
    pub fn symbol(&self) -> &str {
        match self {
            ElementType::Hydrogen => "H",
            ElementType::Helium => "He",
            ElementType::Carbon => "C",
            ElementType::Nitrogen => "N",
            ElementType::Oxygen => "O",
            ElementType::Neon => "Ne",
            ElementType::Magnesium => "Mg",
            ElementType::Silicon => "Si",
            ElementType::Sulfur => "S",
            ElementType::Iron => "Fe",
        }
    }

    /// Get the full name
    pub fn name(&self) -> &str {
        match self {
            ElementType::Hydrogen => "Hydrogen",
            ElementType::Helium => "Helium",
            ElementType::Carbon => "Carbon",
            ElementType::Nitrogen => "Nitrogen",
            ElementType::Oxygen => "Oxygen",
            ElementType::Neon => "Neon",
            ElementType::Magnesium => "Magnesium",
            ElementType::Silicon => "Silicon",
            ElementType::Sulfur => "Sulfur",
            ElementType::Iron => "Iron",
        }
    }

    /// Get the display color for this element
    pub fn color(&self) -> Color {
        match self {
            ElementType::Hydrogen => Color::Rgb { r: 180, g: 210, b: 255 }, // Light blue (most abundant)
            ElementType::Helium => Color::Rgb { r: 255, g: 255, b: 180 },   // Light yellow
            ElementType::Carbon => Color::Rgb { r: 180, g: 180, b: 180 },   // Gray
            ElementType::Nitrogen => Color::Rgb { r: 100, g: 150, b: 255 }, // Blue
            ElementType::Oxygen => Color::Rgb { r: 255, g: 100, b: 100 },   // Red
            ElementType::Neon => Color::Rgb { r: 255, g: 100, b: 200 },     // Pink/magenta
            ElementType::Magnesium => Color::Rgb { r: 200, g: 255, b: 200 }, // Light green
            ElementType::Silicon => Color::Rgb { r: 150, g: 130, b: 100 },   // Brown
            ElementType::Sulfur => Color::Rgb { r: 255, g: 255, b: 100 },    // Yellow
            ElementType::Iron => Color::Rgb { r: 200, g: 150, b: 120 },      // Rust/orange
        }
    }

    /// Get the amount of this element from game state
    pub fn get_amount(&self, game_state: &GameState) -> BigNumber {
        match self {
            ElementType::Hydrogen => game_state.hydrogen,
            ElementType::Helium => game_state.helium,
            ElementType::Carbon => game_state.carbon,
            ElementType::Nitrogen => game_state.nitrogen,
            ElementType::Oxygen => game_state.oxygen,
            ElementType::Neon => game_state.neon,
            ElementType::Magnesium => game_state.magnesium,
            ElementType::Silicon => game_state.silicon,
            ElementType::Sulfur => game_state.sulfur,
            ElementType::Iron => game_state.iron,
        }
    }

    /// Get all elements in order (by abundance in space)
    pub fn all() -> Vec<ElementType> {
        vec![
            ElementType::Hydrogen,
            ElementType::Helium,
            ElementType::Oxygen,
            ElementType::Carbon,
            ElementType::Neon,
            ElementType::Iron,
            ElementType::Nitrogen,
            ElementType::Silicon,
            ElementType::Magnesium,
            ElementType::Sulfur,
        ]
    }
}
