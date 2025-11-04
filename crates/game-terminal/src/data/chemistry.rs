/// Chemistry crafting system
use crate::data::element::ElementType;
use crate::state::big_number::BigNumber;
use crate::state::game_state::GameState;
use std::collections::HashMap;

/// A chemistry recipe that combines elements to create new elements
#[derive(Clone, Debug)]
pub struct ChemistryRecipe {
    /// Unique identifier
    pub id: String,
    
    /// Display name
    pub name: String,
    
    /// The element this recipe produces
    pub output: ElementType,
    
    /// How many of the output element are produced
    pub output_amount: u32,
    
    /// Element requirements (element_type, amount)
    pub element_costs: Vec<(ElementType, u32)>,
    
    /// Energy cost
    pub energy_cost: BigNumber,
    
    /// Matter cost
    pub matter_cost: BigNumber,
    
    /// Time to craft in seconds
    pub craft_time: f64,
    
    /// Recipe IDs that must be completed before this one is available
    pub prerequisites: Vec<String>,
    
    /// Whether this recipe has been unlocked/completed at least once
    pub unlocked: bool,
    
    /// Position in the tree (column, row) for visual layout
    pub position: (u16, u16),
}

impl ChemistryRecipe {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        output: ElementType,
        output_amount: u32,
        element_costs: Vec<(ElementType, u32)>,
        energy_cost: f64,
        matter_cost: f64,
        craft_time: f64,
        position: (u16, u16),
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            output,
            output_amount,
            element_costs,
            energy_cost: BigNumber::from_f64(energy_cost),
            matter_cost: BigNumber::from_f64(matter_cost),
            craft_time,
            prerequisites: Vec::new(),
            unlocked: false,
            position,
        }
    }

    /// Add a prerequisite recipe ID
    pub fn add_prerequisite(&mut self, prerequisite_id: impl Into<String>) {
        self.prerequisites.push(prerequisite_id.into());
    }

    /// Check if player can afford this recipe
    pub fn can_afford(&self, game_state: &GameState) -> bool {
        // Check energy
        if !game_state.energy.can_afford(&self.energy_cost) {
            return false;
        }

        // Check matter
        if !game_state.matter.can_afford(&self.matter_cost) {
            return false;
        }

        // Check each element requirement
        for (element_type, amount) in &self.element_costs {
            let available = element_type.get_amount(game_state);
            let required = BigNumber::from_f64(*amount as f64);
            if !available.can_afford(&required) {
                return false;
            }
        }

        true
    }

    /// Check if prerequisites are met
    pub fn prerequisites_met(&self, chemistry_tree: &ChemistryTree) -> bool {
        if self.prerequisites.is_empty() {
            return true;
        }

        for prereq_id in &self.prerequisites {
            if let Some(prereq_recipe) = chemistry_tree.recipes.get(prereq_id) {
                if !prereq_recipe.unlocked {
                    return false;
                }
            } else {
                return false;
            }
        }

        true
    }
}

/// The chemistry crafting tree
pub struct ChemistryTree {
    /// All recipes indexed by ID
    pub recipes: HashMap<String, ChemistryRecipe>,
    
    /// Root recipes (no prerequisites)
    pub roots: Vec<String>,
}

impl ChemistryTree {
    pub fn new() -> Self {
        Self {
            recipes: HashMap::new(),
            roots: Vec::new(),
        }
    }

    /// Add a recipe to the tree
    pub fn add_recipe(&mut self, recipe: ChemistryRecipe) {
        let id = recipe.id.clone();
        self.recipes.insert(id, recipe);
    }

    /// Mark a recipe as a root (no prerequisites)
    pub fn add_root(&mut self, recipe_id: impl Into<String>) {
        self.roots.push(recipe_id.into());
    }

    /// Get a recipe by ID
    pub fn get_recipe(&self, id: &str) -> Option<&ChemistryRecipe> {
        self.recipes.get(id)
    }

    /// Get a mutable recipe by ID
    pub fn get_recipe_mut(&mut self, id: &str) -> Option<&mut ChemistryRecipe> {
        self.recipes.get_mut(id)
    }

    /// Unlock a recipe (mark as completed)
    pub fn unlock_recipe(&mut self, id: &str) -> bool {
        if let Some(recipe) = self.recipes.get_mut(id) {
            if !recipe.unlocked {
                recipe.unlocked = true;
                return true;
            }
        }
        false
    }
}

/// Create initial chemistry tree with basic recipes
pub fn create_initial_chemistry_tree() -> ChemistryTree {
    let mut tree = ChemistryTree::new();

    // Recipe 1: Hydrogen Fusion (affordable - for testing green state)
    let mut hydrogen_fusion = ChemistryRecipe::new(
        "hydrogen_fusion",
        "Hydrogen Fusion",
        ElementType::Helium,
        1,
        vec![(ElementType::Hydrogen, 4)],
        100.0,    // Low cost - affordable
        1.0,
        5.0,
        (0, 0),
    );
    hydrogen_fusion.unlocked = true; // Already unlocked

    // Recipe 2: Helium Fusion (not affordable - for testing purple/dim state)
    let mut helium_fusion = ChemistryRecipe::new(
        "helium_fusion",
        "Helium Fusion",
        ElementType::Carbon,
        1,
        vec![(ElementType::Helium, 3)],
        50000.0,  // High cost - not affordable
        500.0,
        10.0,
        (1, 0),
    );
    helium_fusion.add_prerequisite("hydrogen_fusion");
    helium_fusion.unlocked = true; // Unlocked but can't afford

    // Recipe 3: Carbon Fusion (locked - for testing gray state)
    let mut carbon_fusion = ChemistryRecipe::new(
        "carbon_fusion",
        "Carbon Fusion",
        ElementType::Oxygen,
        1,
        vec![(ElementType::Carbon, 1), (ElementType::Helium, 1)],
        10000.0,
        10.0,
        15.0,
        (2, 0),
    );
    carbon_fusion.add_prerequisite("helium_fusion");
    carbon_fusion.unlocked = false; // Not unlocked - locked state

    tree.add_recipe(hydrogen_fusion);
    tree.add_recipe(helium_fusion);
    tree.add_recipe(carbon_fusion);

    tree.add_root("hydrogen_fusion");

    tree
}
