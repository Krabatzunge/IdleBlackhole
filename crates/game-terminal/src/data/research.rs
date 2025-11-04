use crate::data::currency::CurrencyType;
use crate::state::big_number::BigNumber;
use crate::state::static_state::{DEFY_RELATIVITY_CHANGE, EINSTEIN_WHO_CHANGE, RELATIVITY_EQUATION_CHANGE};
use crossterm::style::Color;

// Icon pattern for visual representation (5x2 pixel grid)
pub type IconPattern = [[Option<Color>; 5]; 2];

// A research/technology node in the research tree
#[derive(Clone, Debug)]
pub struct ResearchNode {
    // Unique identifier for this research
    pub id: String,
    
    // Display name
    pub name: String,
    
    // Description of what this research does
    pub description: String,
    
    // Icon pattern for visual representation (5x2 grid)
    pub icon: IconPattern,
    
    // Cost to unlock this research
    pub cost: BigNumber,
    
    // Currency type required
    pub currency: CurrencyType,
    
    // Child research nodes (unlocked after this one)
    // These are the IDs of research nodes that depend on this one
    pub children: Vec<String>,
    
    // Whether this research has been unlocked
    pub unlocked: bool,
    
    // Visual position in the tree (for UI layout)
    pub position: (i16, i16), // (column, row)
}

impl ResearchNode {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
        icon: IconPattern,
        cost: f64,
        currency: CurrencyType,
        position: (i16, i16),
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            icon,
            cost: BigNumber::from_f64(cost),
            currency,
            children: Vec::new(),
            unlocked: false,
            position,
        }
    }
    
    // Add a child research that depends on this one
    pub fn add_child(&mut self, child_id: impl Into<String>) {
        self.children.push(child_id.into());
    }
    
    // Check if this research can be unlocked (has enough currency)
    pub fn can_unlock(&self, available: &BigNumber) -> bool {
        !self.unlocked && available.can_afford(&self.cost)
    }
}

// The complete research tree
pub struct ResearchTree {
    // All research nodes indexed by ID
    pub nodes: std::collections::HashMap<String, ResearchNode>,
    
    /// Root research nodes (no prerequisites)
    pub roots: Vec<String>,
}

impl ResearchTree {
    pub fn new() -> Self {
        Self {
            nodes: std::collections::HashMap::new(),
            roots: Vec::new(),
        }
    }
    
    /// Add a research node to the tree
    pub fn add_node(&mut self, node: ResearchNode) {
        let id = node.id.clone();
        self.nodes.insert(id, node);
    }
    
    /// Mark a node as a root (starting node)
    pub fn add_root(&mut self, node_id: impl Into<String>) {
        self.roots.push(node_id.into());
    }
    
    /// Get a research node by ID
    pub fn get_node(&self, id: &str) -> Option<&ResearchNode> {
        self.nodes.get(id)
    }
    
    /// Get a mutable research node by ID
    pub fn get_node_mut(&mut self, id: &str) -> Option<&mut ResearchNode> {
        self.nodes.get_mut(id)
    }
    
    /// Unlock a research node (spend the currency)
    pub fn unlock_node(&mut self, id: &str) -> bool {
        if let Some(node) = self.nodes.get_mut(id) {
            if !node.unlocked {
                node.unlocked = true;
                return true;
            }
        }
        false
    }

    /// Check if a research node is unlocked
    pub fn is_unlocked(&self, id: &str) -> bool {
        if let Some(node) = self.nodes.get(id) {
            return node.unlocked;
        }
        false
    }
    
    /// Check if all prerequisites for a node are met
    pub fn can_unlock_node(&self, id: &str) -> bool {
        // Check if this node exists
        if let Some(node) = self.nodes.get(id) {
            if node.unlocked {
                return false; // Already unlocked
            }
            
            // Check if any parent nodes exist that require this as a child
            // If we find an unlocked parent with this node as a child, we can unlock it
            // If this is a root node, we can unlock it
            if self.roots.contains(&node.id) {
                return true;
            }
            
            // Check if at least one parent is unlocked
            for (_, parent_node) in &self.nodes {
                if parent_node.unlocked && parent_node.children.contains(&node.id) {
                    return true;
                }
            }
            
            return false;
        }
        false
    }
    
    /// Get all nodes at a specific position (column, row)
    pub fn get_nodes_at_position(&self, column: i16, row: i16) -> Vec<&ResearchNode> {
        self.nodes
            .values()
            .filter(|node| node.position == (column, row))
            .collect()
    }
    
    /// Get the dimensions of the tree (max column, max row)
    pub fn dimensions(&self) -> (i16, i16) {
        let mut max_col = 0;
        let mut max_row = 0;
        
        for node in self.nodes.values() {
            max_col = max_col.max(node.position.0);
            max_row = max_row.max(node.position.1);
        }
        
        (max_col + 1, max_row + 1)
    }
}

impl Default for ResearchTree {
    fn default() -> Self {
        Self::new()
    }
}

/// Icon creation helpers
pub mod icons {
    use crossterm::style::Color;
    use super::IconPattern;
    
    pub fn first_conversion() -> IconPattern {
        let color = Color::Rgb { r: 120, g: 80, b: 180 };
        [
            [Some(color), Some(color), Some(color), Some(color), Some(color)],
            [Some(color), None, Some(color), None, Some(color)],
        ]
    }
    
    pub fn stable_matter_1() -> IconPattern {
        let color = Color::Rgb { r: 150, g: 120, b: 200 };
        [
            [None, None, Some(color), None, None],
            [None, None, Some(color), None, None],
        ]
    }
    
    pub fn defy_relativity() -> IconPattern {
        let color = Color::Rgb { r: 150, g: 100, b: 255 };
        [
            [None, Some(color), Some(color), Some(color), None],
            [None, Some(color), None, Some(color), None],
        ]
    }
    
    pub fn stable_matter_2() -> IconPattern {
        let color = Color::Rgb { r: 120, g: 255, b: 220 };
        [
            [None, Some(color), None, Some(color), None],
            [None, Some(color), None, Some(color), None],
        ]
    }
    
    pub fn circle_filled() -> IconPattern {
        let color = Color::Rgb { r: 100, g: 150, b: 255 };
        [
            [None, Some(color), Some(color), Some(color), None],
            [Some(color), Some(color), Some(color), Some(color), Some(color)],
        ]
    }
    
    pub fn stable_matter_3() -> IconPattern {
        let color = Color::Rgb { r: 255, g: 220, b: 100 };
        [
            [Some(color), None, Some(color), None, Some(color)],
            [Some(color), None, Some(color), None, Some(color)],
        ]
    }
    
    pub fn circle() -> IconPattern {
        let color = Color::Rgb { r: 80, g: 80, b: 120 };
        [
            [None, Some(color), Some(color), Some(color), None],
            [Some(color), None, None, None, Some(color)],
        ]
    }

    pub fn ultimate_matter() -> IconPattern {
        let color = Color::Rgb { r: 255, g: 100, b: 200 };
        [
            [Some(color), None, None, None, Some(color)],
            [Some(color), None, None, None, Some(color)],
        ]
    }

    pub fn white_matter() -> IconPattern {
        let color = Color::Rgb { r: 255, g: 255, b: 255 };
        [
            [None, Some(color), None, Some(color), None],
            [Some(color), None, Some(color), None, Some(color)],
        ]
    }

    pub fn matter_production() -> IconPattern {
        let color = Color::Rgb { r: 200, g: 150, b: 50 };
        [
            [Some(color), Some(color), None, Some(color), Some(color)],
            [Some(color), None, None, None, Some(color)],
        ]
    }

    pub fn chemistry_lab() -> IconPattern {
        let color = Color::Rgb { r: 100, g: 200, b: 150 };
        [
            [None, Some(color), Some(color), Some(color), None],
            [Some(color), None, Some(color), None, Some(color)],
        ]
    }
}

/// Create the initial research tree
pub fn create_initial_research_tree() -> ResearchTree {
    let mut tree = ResearchTree::new();
    
    // Row 0 - Starting technologies
    let mut first_conversion = ResearchNode::new(
        "first_conversion",
        "The First Conversion",
        "Convert your first energy into matter. Unlocks matter conversion.",
        icons::first_conversion(),
        10000.0,
        CurrencyType::Energy,
        (0, 0),
    );
    first_conversion.add_child("stable_matter_1");
    first_conversion.add_child("defy_relativity");
    first_conversion.add_child("white_matter");
    first_conversion.add_child("matter_production");
    
    // Special Tree
    let white_matter = ResearchNode::new(
        "white_matter",
        "White Matter",
        format!("Unlocks the ability to convert energy into white matter."),
        icons::white_matter(),
        50.0,
        CurrencyType::Matter,
        (1, 0),
    );

    // Relativity Tree
    let mut defy_relativity = ResearchNode::new(
        "defy_relativity",
        "Defy Relativity",
        format!("Highly condense matter. Energy tick interval {}s", DEFY_RELATIVITY_CHANGE),
        icons::defy_relativity(),
        15.0,
        CurrencyType::Matter,
        (1, 1),
    );
    defy_relativity.add_child("relativity_equation");
    
    let mut relativity_equation = ResearchNode::new(
        "relativity_equation",
        "4e=mc²",
        format!("Further improve energy-matter conversion. Energy tick interval {}s", RELATIVITY_EQUATION_CHANGE),
        icons::circle_filled(),
        750.0,
        CurrencyType::Matter,
        (1, 2),
    );
    relativity_equation.add_child("einstein_who");
    
    let einstein_who = ResearchNode::new(
        "einstein_who",
        "Einstein Who?",
        format!("Master energy-matter manipulation. Energy tick interval {}s", EINSTEIN_WHO_CHANGE),
        icons::circle(),
        3000.0,
        CurrencyType::Matter,
        (1, 3),
    );

    // Stable Matter Tree
    let mut stable_matter_1 = ResearchNode::new(
        "stable_matter_1",
        "Stable Matter I",
        "Matter becomes more stable. Unlock Tier 5 particles.",
        icons::stable_matter_1(),
        1.0,
        CurrencyType::Matter,
        (0, 1),
    );
    stable_matter_1.add_child("stable_matter_2");

    let mut stable_matter_2 = ResearchNode::new(
        "stable_matter_2",
        "Stable Matter II",
        "Further increase matter stability. Unlock Tier 6 particles.",
        icons::stable_matter_2(),
        10.0,
        CurrencyType::Matter,
        (0, 2),
    );
    stable_matter_2.add_child("stable_matter_3");

    let mut stable_matter_3 = ResearchNode::new(
        "stable_matter_3",
        "Stable Matter III",
        "Achieve perfect matter stability. Unlock Tier 7 particles",
        icons::stable_matter_3(),
        100.0,
        CurrencyType::Matter,
        (0, 3),
    );
    stable_matter_3.add_child("ultimate_matter");

    let ultimate_matter = ResearchNode::new(
        "ultimate_matter",
        "Quantum Matter Synthesis",
        "Master dark matter manipulation. Unlocks Tier 8 particles",
        icons::ultimate_matter(),
        1000.0,
        CurrencyType::Matter,
        (0, 4),
    );

    // Matter production tree
    let mut matter_production = ResearchNode::new(
        "matter_production",
        "Matter Production",
        "Increase matter production from energy. + 100% matter production.",
        icons::matter_production(),
        500_000.0,
        CurrencyType::Energy,
        (-1, 0),
    );
    matter_production.add_child("chemistry_lab");

    // Chemistry Lab unlock
    let chemistry_lab = ResearchNode::new(
        "chemistry_lab",
        "Chemistry Lab",
        "Unlock the Chemistry Lab. Combine elements and discover new reactions.",
        icons::chemistry_lab(),
        50.0,
        CurrencyType::Matter,
        (-1, 1),
    );

    // Add all nodes to tree
    tree.add_node(first_conversion);
    tree.add_node(stable_matter_1);
    tree.add_node(defy_relativity);
    tree.add_node(stable_matter_2);
    tree.add_node(relativity_equation);
    tree.add_node(stable_matter_3);
    tree.add_node(ultimate_matter);
    tree.add_node(einstein_who);
    tree.add_node(white_matter);
    tree.add_node(matter_production);
    tree.add_node(chemistry_lab);
    
    // Mark root node
    tree.add_root("first_conversion");
    
    tree
}
