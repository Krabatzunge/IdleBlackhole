/// Chemistry lab view state for navigation
use crate::data::chemistry::ChemistryTree;

pub struct ChemistryView {
    /// Currently selected recipe ID
    pub selected_recipe_id: Option<String>,
}

impl ChemistryView {
    pub fn new() -> Self {
        Self {
            selected_recipe_id: None,
        }
    }
    
    /// Initialize view with the first root recipe selected
    pub fn initialize(&mut self, tree: &ChemistryTree) {
        if !tree.roots.is_empty() {
            self.selected_recipe_id = Some(tree.roots[0].clone());
        }
    }
    
    /// Move selection in a direction (WASD)
    pub fn move_selection(&mut self, tree: &ChemistryTree, direction: Direction) {
        if let Some(current_id) = &self.selected_recipe_id {
            if let Some(current_recipe) = tree.recipes.get(current_id) {
                let current_pos = current_recipe.position;
                
                // Find the closest recipe in the desired direction
                let target_pos = match direction {
                    Direction::Up => (current_pos.0, current_pos.1.saturating_sub(1)),
                    Direction::Down => (current_pos.0, current_pos.1 + 1),
                    Direction::Left => (current_pos.0.saturating_sub(1), current_pos.1),
                    Direction::Right => (current_pos.0 + 1, current_pos.1),
                };
                
                // Find recipe at target position
                for (id, recipe) in &tree.recipes {
                    if recipe.position == target_pos {
                        self.selected_recipe_id = Some(id.clone());
                        return;
                    }
                }
            }
        }
    }
}

pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
