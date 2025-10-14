/// Currency types used in the game
use crossterm::style::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CurrencyType {
    Energy,
    Matter,
}

impl CurrencyType {
    /// Get the display name for the currency
    pub fn name(&self) -> &str {
        match self {
            CurrencyType::Energy => "Energy",
            CurrencyType::Matter => "Matter",
        }
    }
    
    /// Get the icon/symbol for the currency
    pub fn icon(&self) -> char {
        match self {
            CurrencyType::Energy => '◉',
            CurrencyType::Matter => '◈', // Dark matter diamond/crystal
        }
    }
    
    /// Get the color for the currency
    pub fn color(&self) -> Color {
        match self {
            CurrencyType::Energy => Color::Rgb { r: 255, g: 200, b: 100 }, // Golden
            CurrencyType::Matter => Color::Rgb { r: 200, g: 160, b: 255 },  // Dark purple
        }
    }
}
