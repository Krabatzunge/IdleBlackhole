/// Data structures for game systems
pub mod currency;
pub mod research;

pub use currency::CurrencyType;
pub use research::{ResearchNode, ResearchTree, create_initial_research_tree};
pub mod particle;