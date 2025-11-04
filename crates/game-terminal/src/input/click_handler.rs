#[derive(Debug, Clone)]
pub enum GameAction {
    SelectMenuItem(usize),
    BuyParticle(usize),
    UpgradeBlackhole,
    CollectMatter,
    SelectResearchNode(String),
    UnlockResearch(String),
    ScrollResearchUp,
    ScrollResearchDown,
    ConfirmQuit,
    CancelQuit,
}

pub struct ClickRegion {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub action: GameAction,
}

impl ClickRegion {
    pub fn contains(&self, x: u16, y: u16) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

// Manages clickable regions for the current frame
// Automatically invalidates regions from previous frame when new frame starts
pub struct ClickHandler {
    regions: Vec<ClickRegion>,
    frame_started: bool,
}

impl ClickHandler {
    pub fn new() -> Self {
        Self {
            regions: Vec::new(),
            frame_started: false,
        }
    }

    // Start a new frame - clears all previous regions
    pub fn begin_frame(&mut self) {
        self.regions.clear();
        self.frame_started = true;
    }

    // Register a clickable region for this frame
    pub fn register_click(&mut self, x: u16, y: u16, width: u16, height: u16, action: GameAction) {
        self.regions.push(ClickRegion {
            x,
            y,
            width,
            height,
            action,
        });
    }

    // End the current frame - marks that all regions have been registered
    pub fn end_frame(&mut self) {
        self.frame_started = false;
    }

    // Handle a mouse click at the given coordinates
    // Returns the action if a region was clicked, None otherwise
    pub fn handle_click(&mut self, x: u16, y: u16) -> Option<GameAction> {
        // Find the first region that contains this click (front-to-back order)
        for region in self.regions.iter().rev() {
            if region.contains(x, y) {
                return Some(region.action.clone());
            }
        }
        None
    }

    // Get the number of registered regions (for debugging)
    pub fn region_count(&self) -> usize {
        self.regions.len()
    }
}

impl Default for ClickHandler {
    fn default() -> Self {
        Self::new()
    }
}
