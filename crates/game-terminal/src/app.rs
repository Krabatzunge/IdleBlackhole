use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, MouseEvent, MouseEventKind, MouseButton},
};
use rand::{rngs::StdRng, SeedableRng};
use std::{
    f32::consts::PI,
    io,
    time::Duration,
};

use crate::input::{ClickHandler, GameAction};
use crate::ui::blackhole::black_hole;
use crate::data::research::ResearchTree;
use crate::state::game_state::GameState;
use crate::layout::Layout;
use crate::ui::blackhole::particle::Particle;
use crate::theme::CONTENT_BG;
use crate::ui;
use crate::ui::quit_dialog::render_quit_dialog;
use crate::ui::research::ResearchTreeView;
use crate::ui::chemistry::ChemistryView;
use crate::view::{MenuItem, View};
use crate::discord_presence::{DiscordState, get_discord_client_id};
use crate::rendering::BufferedRenderer;
use crate::rendering::FrameBuffer;

pub struct App {
    running: bool,
    tick: u64,
    menu_items: Vec<MenuItem>,
    selected_index: usize,
    particles: Vec<Particle>,
    rng: StdRng,
    pub game_state: GameState,
    //pub research_tree: ResearchTree,
    pub research_view: ResearchTreeView,
    pub chemistry_view: ChemistryView,
    last_update_time: std::time::Instant,
    session_start: std::time::Instant,
    discord: Option<DiscordState>,
    last_discord_update: std::time::Instant,
    show_quit_dialog: bool,
    renderer: BufferedRenderer,
    click_handler: ClickHandler,
}

impl App {
    pub fn new() -> Self {
        let rng = StdRng::seed_from_u64(0x1D1E_B10C);
        
        let game_state = GameState::new();
        
        let mut research_view = ResearchTreeView::new();
        research_view.initialize(&game_state.research_tree);
        
        let mut chemistry_view = ChemistryView::new();
        chemistry_view.initialize(&game_state.chemistry_tree);
        
        // Initialize Discord Rich Presence
        let discord_client_id = get_discord_client_id();
        let mut discord = DiscordState::new();

        // Try to connect and set initial presence
        let discord_state = match discord.connect(&discord_client_id) {
            Ok(_) => {
                // Set initial presence
                let _ = discord.update_presence(
                    "Spawning particles",
                    "In the void"
                );
                Some(discord)
            }
            Err(_) => {
                // Discord not available, continue without it
                None
            }
        };

        // Start with no visual particles
        let particles = Vec::new();

        let now = std::time::Instant::now();
        
        // Initialize buffered renderer with current terminal size
        let (width, height) = crossterm::terminal::size().unwrap_or((120, 40));
        let renderer = BufferedRenderer::new(width, height);
        
        Self {
            running: true,
            tick: 0,
            menu_items: vec![
                MenuItem {
                    label: "Black Hole Core",
                    view: View::BlackHole,
                },
                MenuItem {
                    label: "Research Lab",
                    view: View::Research,
                },
                MenuItem {
                    label: "Chemistry Lab",
                    view: View::Chemistry,
                },
                MenuItem {
                    label: "Upgrades",
                    view: View::Upgrades,
                },
                MenuItem {
                    label: "Galaxy Map",
                    view: View::GalaxyMap,
                },
            ],
            selected_index: 0,
            particles,
            rng,
            game_state,
            research_view,
            chemistry_view,
            last_update_time: now,
            session_start: now,
            discord: discord_state,
            last_discord_update: now,
            show_quit_dialog: false,
            renderer,
            click_handler: ClickHandler::new(),
        }
    }

    pub fn run(&mut self) -> io::Result<()> {
        // Frame rate limiter - ensures consistent ~60 FPS regardless of input events
        let frame_duration = Duration::from_millis(16); // ~62.5 FPS (close to 60)
        let mut last_frame_time = std::time::Instant::now();
        
        while self.running {
            // Calculate time for this frame
            let now = std::time::Instant::now();
            let elapsed = now.duration_since(last_frame_time);
            
            // Sleep if we're running ahead of schedule
            if elapsed < frame_duration {
                std::thread::sleep(frame_duration - elapsed);
            }
            last_frame_time = std::time::Instant::now();
            
            // Main game loop
            self.render()?;
            self.handle_input()?;
            self.update();
        }
        
        // Cleanup Discord presence when exiting
        if let Some(discord) = &mut self.discord {
            let _ = discord.clear_presence();
        }
        
        Ok(())
    }

    fn render(&mut self) -> io::Result<()> {
        let layout = Layout::compute(self)?;
        
        // Check for terminal resize
        if let Ok((width, height)) = crossterm::terminal::size() {
            if width != self.renderer.terminal_width || height != self.renderer.terminal_height {
                self.renderer.resize(width, height);
            }
        }
        
        // Begin new click frame - clear all previous click regions
        self.click_handler.begin_frame();
        
        // Get data we need before borrowing buffer
        let active_label = self.menu_items[self.selected_index].label;
        let session_duration = self.session_start.elapsed();
        let show_quit_dialog = self.show_quit_dialog;
        let menu_items = &self.menu_items;
        let selected_index = self.selected_index;
        let tick = self.tick;
        let current_view = self.current_view();
        let particles = &self.particles;
        let game_state = &self.game_state;
        let research_view = &mut self.research_view;

        // Get mutable references to both buffer and click_handler
        let buffer = self.renderer.get_current_frame_mut();
        let click_handler = &mut self.click_handler;

        // Render UI components to buffer
        ui::title::render_title(buffer, &layout, active_label)?;
        ui::sidebar::render_sidebar(buffer, click_handler, &layout, menu_items, selected_index)?;
        
        // Render main content
        Self::render_main_content_static(
            buffer,
            click_handler,
            &layout,
            &current_view,
            particles,
            tick,
            game_state,
            research_view,
            &self.chemistry_view,
        )?;
        
        ui::status::render_status_bar(buffer, &layout, tick, session_duration)?;

        // Render quit confirmation dialog on top if showing
        if show_quit_dialog {
            render_quit_dialog(buffer, click_handler, &layout)?;
        }

        // End click frame - all clickable regions have been registered
        self.click_handler.end_frame();

        // Flush buffer (compares and writes only changes)
        let stdout = io::stdout();
        let mut stdout = stdout.lock();
        self.renderer.flush(&mut stdout)?;
        
        Ok(())
    }

    fn render_main_content_static(
        buffer: &mut FrameBuffer,
        click_handler: &mut ClickHandler,
        layout: &Layout,
        current_view: &View,
        particles: &[Particle],
        tick: u64,
        game_state: &GameState,
        research_view: &mut ResearchTreeView,
        chemistry_view: &ChemistryView,
    ) -> io::Result<()> {
        // Fill background first
        if layout.content_width > 0 {
            crate::rendering::draw_rect(
                buffer,
                layout.content_left.saturating_sub(1),
                layout.content_top,
                layout.content_width + 2,
                layout.status_row - layout.content_top,
                ' ',
                CONTENT_BG,
                CONTENT_BG,
            );
        }

        match current_view {
            View::BlackHole => black_hole::render_black_hole(
                buffer,
                click_handler,
                layout,
                particles,
                tick,
                game_state,
            ),
            View::Research => {
                ui::research::render_research_tree(
                    buffer,
                    click_handler,
                    layout,
                    &game_state.research_tree,
                    research_view,
                    game_state,
                )
            }
            View::Chemistry => {
                ui::chemistry::render_chemistry_lab(
                    buffer,
                    click_handler,
                    layout,
                    game_state,
                    chemistry_view,
                )
            }
            View::Upgrades => {
                black_hole::render_placeholder(buffer, layout, "Upgrade bay coming soon.")
            }
            View::GalaxyMap => {
                black_hole::render_placeholder(buffer, layout, "Galaxy map intel unavailable.")
            }
        }
    }

    fn handle_input(&mut self) -> io::Result<()> {
        // Consume ALL available events without blocking (poll with 0ms timeout)
        // This prevents mouse move events from flooding the queue
        while event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Mouse(mouse_event) => {
                    // Handle mouse events
                    if let MouseEventKind::Down(MouseButton::Left) = mouse_event.kind {
                        // Get the action from click handler
                        if let Some(action) = self.click_handler.handle_click(mouse_event.column, mouse_event.row) {
                            self.execute_action(action)?;
                        }
                    }
                    // Note: MouseEventKind::Moved and other events are silently consumed
                }
                Event::Key(KeyEvent { code, .. }) => {
                    // Handle quit dialog input separately
                    if self.show_quit_dialog {
                    match code {
                        KeyCode::Char('y') | KeyCode::Char('Y') => {
                            self.running = false;
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                            self.show_quit_dialog = false;
                        }
                        _ => {}
                    }
                    return Ok(());
                }
                
                // Normal input handling
                match code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        self.show_quit_dialog = true;
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        if self.selected_index == 0 {
                            self.selected_index = self.menu_items.len() - 1;
                        } else {
                            self.selected_index -= 1;
                        }
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        if self.selected_index + 1 < self.menu_items.len() {
                            self.selected_index += 1;
                        } else {
                            self.selected_index = 0;
                        }
                    }
                    KeyCode::Home => self.selected_index = 0,
                    KeyCode::End => {
                        if !self.menu_items.is_empty() {
                            self.selected_index = self.menu_items.len() - 1;
                        }
                    }
                    // Research Lab & Chemistry Lab navigation - WASD
                    KeyCode::Char('w') | KeyCode::Char('W') => {
                        if self.current_view() == View::Research {
                            self.research_view.move_selection(&self.game_state.research_tree, ui::research::Direction::Up);
                            self.research_view.update_camera(&self.game_state.research_tree);
                        } else if self.current_view() == View::Chemistry {
                            self.chemistry_view.move_selection(&self.game_state.chemistry_tree, ui::chemistry::Direction::Up);
                        }
                    }
                    KeyCode::Char('a') | KeyCode::Char('A') => {
                        if self.current_view() == View::Research {
                            self.research_view.move_selection(&self.game_state.research_tree, ui::research::Direction::Left);
                            self.research_view.update_camera(&self.game_state.research_tree);
                        } else if self.current_view() == View::Chemistry {
                            self.chemistry_view.move_selection(&self.game_state.chemistry_tree, ui::chemistry::Direction::Left);
                        }
                    }
                    KeyCode::Char('s') | KeyCode::Char('S') => {
                        if self.current_view() == View::Research {
                            self.research_view.move_selection(&self.game_state.research_tree, ui::research::Direction::Down);
                            self.research_view.update_camera(&self.game_state.research_tree);
                        } else if self.current_view() == View::Chemistry {
                            self.chemistry_view.move_selection(&self.game_state.chemistry_tree, ui::chemistry::Direction::Down);
                        }
                    }
                    KeyCode::Char('d') | KeyCode::Char('D') => {
                        if self.current_view() == View::Research {
                            self.research_view.move_selection(&self.game_state.research_tree, ui::research::Direction::Right);
                            self.research_view.update_camera(&self.game_state.research_tree);
                        } else if self.current_view() == View::Chemistry {
                            self.chemistry_view.move_selection(&self.game_state.chemistry_tree, ui::chemistry::Direction::Right);
                        }
                    }
                    // Game interactions - buy particles by tier
                    KeyCode::Char('1') => {
                        if self.current_view() == View::BlackHole {
                            if self.game_state.buy_particle(0) {
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('2') => {
                        if self.current_view() == View::BlackHole {
                            if self.game_state.buy_particle(1) {
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('3') => {
                        if self.current_view() == View::BlackHole {
                            if self.game_state.buy_particle(2) {
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('4') => {
                        if self.current_view() == View::BlackHole {
                            if self.game_state.buy_particle(3) {
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('5') => {
                        if self.current_view() == View::BlackHole {
                            if self.game_state.buy_particle(4) {
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('6') => {
                        if self.current_view() == View::BlackHole {
                            if self.game_state.buy_particle(5) {
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('7') => {
                        if self.current_view() == View::BlackHole {
                            if self.game_state.buy_particle(6) {
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('8') => {
                        if self.current_view() == View::BlackHole {
                            if self.game_state.buy_particle(7) {
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('b') | KeyCode::Char('B') => {
                        if self.current_view() == View::BlackHole {
                            self.game_state.upgrade_blackhole();
                        }
                    }
                    KeyCode::Char('r') | KeyCode::Char('R') => {
                        if self.current_view() == View::BlackHole {
                            if self.game_state.can_collect_matter() && self.game_state.research_tree.is_unlocked("first_conversion") {
                                self.game_state.collect_matter();
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('c') | KeyCode::Char('C') => {
                        // Manual click for energy for DEBUGGING
                        if self.current_view() == View::BlackHole {
                            use crate::state::big_number::BigNumber;
                            self.game_state.add_energy(BigNumber::from_f64(1.0));
                        }
                    }
                    KeyCode::Char(' ') => {
                        // Purchase research node or start crafting
                        if self.current_view() == View::Research {
                            if let Some(selected_id) = &self.research_view.selected_node_id.clone() {
                                self.execute_unlock_current_research(&selected_id)?;
                            }
                        } else if self.current_view() == View::Chemistry {
                            if let Some(selected_id) = &self.chemistry_view.selected_recipe_id.clone() {
                                self.start_crafting_recipe(&selected_id);
                            }
                        }
                    }
                    KeyCode::Enter => {}
                    _ => {}
                }
                }
                _ => {} // Ignore other events
            }
        }
        Ok(())
    }

    /// Execute a game action triggered by mouse click
    fn execute_action(&mut self, action: GameAction) -> io::Result<()> {
        match action {
            GameAction::SelectMenuItem(index) => {
                if index < self.menu_items.len() {
                    self.selected_index = index;
                }
            }
            GameAction::BuyParticle(tier) => {
                if self.current_view() == View::BlackHole {
                    if self.game_state.buy_particle(tier) {
                        self.sync_particle_count();
                    }
                }
            }
            GameAction::UpgradeBlackhole => {
                if self.current_view() == View::BlackHole {
                    self.game_state.upgrade_blackhole();
                }
            }
            GameAction::CollectMatter => {
                if self.current_view() == View::BlackHole {
                    if self.game_state.can_collect_matter() {
                        self.game_state.collect_matter();
                        self.sync_particle_count();
                    }
                }
            }
            GameAction::SelectResearchNode(node_id) => {
                if self.current_view() == View::Research {
                    // Just select the node (don't unlock it)
                    self.research_view.selected_node_id = Some(node_id);
                    self.research_view.update_camera(&self.game_state.research_tree);
                }
            }
            GameAction::UnlockResearch(node_id) => {
                self.execute_unlock_current_research(&node_id)?;
            }
            GameAction::ScrollResearchUp => {
                if self.current_view() == View::Research {
                    // Scroll up by decreasing camera Y offset
                    self.research_view.camera_offset.1 -= 1;
                }
            }
            GameAction::ScrollResearchDown => {
                if self.current_view() == View::Research {
                    // Scroll down by increasing camera Y offset
                    self.research_view.camera_offset.1 += 1;
                }
            }
            GameAction::ConfirmQuit => {
                self.running = false;
            }
            GameAction::CancelQuit => {
                self.show_quit_dialog = false;
            }
        }
        Ok(())
    }

    /// Start crafting a recipe if prerequisites are met and resources available
    fn start_crafting_recipe(&mut self, recipe_id: &str) {
        // Clone necessary data first to avoid borrow conflicts
        let (element_costs, energy_cost, matter_cost) = {
            if let Some(recipe) = self.game_state.chemistry_tree.recipes.get(recipe_id) {
                // Check if already crafting something
                if self.game_state.active_recipe.is_some() {
                    return; // Can't start new recipe while one is in progress
                }
                
                // Check prerequisites
                if !recipe.prerequisites_met(&self.game_state.chemistry_tree) {
                    return; // Prerequisites not met
                }
                
                // Check if can afford
                if !recipe.can_afford(&self.game_state) {
                    return; // Not enough resources
                }
                
                (recipe.element_costs.clone(), recipe.energy_cost.clone(), recipe.matter_cost.clone())
            } else {
                return;
            }
        };
            
        // Deduct resources
        for (element_type, amount) in &element_costs {
                let cost = crate::state::big_number::BigNumber::from_f64(*amount as f64);
                match element_type {
                    crate::data::element::ElementType::Hydrogen => {
                        self.game_state.hydrogen = self.game_state.hydrogen.subtract(&cost);
                    }
                    crate::data::element::ElementType::Helium => {
                        self.game_state.helium = self.game_state.helium.subtract(&cost);
                    }
                    crate::data::element::ElementType::Carbon => {
                        self.game_state.carbon = self.game_state.carbon.subtract(&cost);
                    }
                    crate::data::element::ElementType::Nitrogen => {
                        self.game_state.nitrogen = self.game_state.nitrogen.subtract(&cost);
                    }
                    crate::data::element::ElementType::Oxygen => {
                        self.game_state.oxygen = self.game_state.oxygen.subtract(&cost);
                    }
                    crate::data::element::ElementType::Neon => {
                        self.game_state.neon = self.game_state.neon.subtract(&cost);
                    }
                    crate::data::element::ElementType::Magnesium => {
                        self.game_state.magnesium = self.game_state.magnesium.subtract(&cost);
                    }
                    crate::data::element::ElementType::Silicon => {
                        self.game_state.silicon = self.game_state.silicon.subtract(&cost);
                    }
                    crate::data::element::ElementType::Sulfur => {
                        self.game_state.sulfur = self.game_state.sulfur.subtract(&cost);
                    }
                    crate::data::element::ElementType::Iron => {
                        self.game_state.iron = self.game_state.iron.subtract(&cost);
                    }
                }
            }
            
        // Deduct energy and matter
        self.game_state.energy = self.game_state.energy.subtract(&energy_cost);
        self.game_state.spend_matter(&matter_cost);
        
        // Start crafting
        self.game_state.active_recipe = Some(recipe_id.to_string());
        self.game_state.crafting_progress = 0.0;
    }
    
    /// Update crafting progress and complete recipes
    fn update_crafting_progress(&mut self, delta: f64) {
        if let Some(active_recipe_id) = &self.game_state.active_recipe.clone() {
            if let Some(recipe) = self.game_state.chemistry_tree.recipes.get(active_recipe_id) {
                // Increment progress
                self.game_state.crafting_progress += delta;
                
                // Check if complete
                if self.game_state.crafting_progress >= recipe.craft_time {
                    // Award output
                    let output_amount = crate::state::big_number::BigNumber::from_f64(recipe.output_amount as f64);
                    match recipe.output {
                        crate::data::element::ElementType::Hydrogen => {
                            self.game_state.hydrogen = self.game_state.hydrogen.add(&output_amount);
                        }
                        crate::data::element::ElementType::Helium => {
                            self.game_state.helium = self.game_state.helium.add(&output_amount);
                        }
                        crate::data::element::ElementType::Carbon => {
                            self.game_state.carbon = self.game_state.carbon.add(&output_amount);
                        }
                        crate::data::element::ElementType::Nitrogen => {
                            self.game_state.nitrogen = self.game_state.nitrogen.add(&output_amount);
                        }
                        crate::data::element::ElementType::Oxygen => {
                            self.game_state.oxygen = self.game_state.oxygen.add(&output_amount);
                        }
                        crate::data::element::ElementType::Neon => {
                            self.game_state.neon = self.game_state.neon.add(&output_amount);
                        }
                        crate::data::element::ElementType::Magnesium => {
                            self.game_state.magnesium = self.game_state.magnesium.add(&output_amount);
                        }
                        crate::data::element::ElementType::Silicon => {
                            self.game_state.silicon = self.game_state.silicon.add(&output_amount);
                        }
                        crate::data::element::ElementType::Sulfur => {
                            self.game_state.sulfur = self.game_state.sulfur.add(&output_amount);
                        }
                        crate::data::element::ElementType::Iron => {
                            self.game_state.iron = self.game_state.iron.add(&output_amount);
                        }
                    }
                    
                    // Mark recipe as unlocked
                    if let Some(recipe_mut) = self.game_state.chemistry_tree.recipes.get_mut(active_recipe_id) {
                        recipe_mut.unlocked = true;
                    }
                    
                    // Clear active recipe
                    self.game_state.active_recipe = None;
                    self.game_state.crafting_progress = 0.0;
                }
            }
        }
    }

    fn execute_unlock_current_research(&mut self, node_id: &str) -> io::Result<()> {
        if self.current_view() == View::Research {
            if let Some(node) = self.game_state.research_tree.get_node(node_id) {
                // Check if we can unlock
                if !node.unlocked && self.game_state.research_tree.can_unlock_node(node_id) {
                    let node_cost = node.cost.clone();
                    let node_currency = node.currency;
                    
                    let can_afford = match node_currency {
                        crate::data::currency::CurrencyType::Energy => {
                            self.game_state.energy.can_afford(&node_cost)
                        }
                        crate::data::currency::CurrencyType::Matter => {
                            self.game_state.matter.can_afford(&node_cost)
                        }
                    };
                    
                    if can_afford {
                        // Spend currency
                        match node_currency {
                            crate::data::currency::CurrencyType::Energy => {
                                self.game_state.energy = self.game_state.energy.subtract(&node_cost);
                            }
                            crate::data::currency::CurrencyType::Matter => {
                                self.game_state.spend_matter(&node_cost);
                            }
                        }
                        // Unlock the node
                        self.game_state.research_tree.unlock_node(node_id);
                    }
                }
            }
        }
        Ok(())
    }

    fn update(&mut self) {
        let now = std::time::Instant::now();
        
        // Increment tick counter (frame counter for animations)
        self.tick = self.tick.wrapping_add(1);
        
        // Update time-based feeding system
        let delta = now.duration_since(self.last_update_time).as_secs_f64();
        self.last_update_time = now;
        
        self.game_state.update_feeding(delta);
        
        // Update chemistry crafting progress
        self.update_crafting_progress(delta);
        
        // Update Discord Rich Presence every 2 seconds
        if now.duration_since(self.last_discord_update).as_secs_f64() >= 2.0 {
            self.last_discord_update = now;
            if let Some(discord) = &mut self.discord {
                let energy = format!("{}", self.game_state.energy);
                let matter = format!("{}", self.game_state.matter);
                let details = "Managing the black hole";
                let state = format!("Energy: {} | Matter: {}", energy, matter);
                let _ = discord.update_presence(details, &state);
            }
        }
        
        // Update particle simulation
        let (min_radius, max_radius) = self.radius_bounds();

        for particle in &mut self.particles {
            // Update orbital position
            particle.angle += particle.angular_velocity * 0.3;
            if particle.angle > 2.0 * PI {
                particle.angle -= 2.0 * PI;
            }

            // Particles gradually spiral inward (accretion) - slower rate
            particle.radius *= 0.9995;

            // As particles get closer, they orbit faster (conservation of angular momentum)
            particle.angular_velocity *= 1.0005;

            // Update brightness pulsing (slower)
            particle.brightness = (particle.brightness + 0.02).min(1.0);

            // Check if particle crossed event horizon
            if particle.radius < min_radius {
                // Respawn at outer edge with same tier
                let tier = particle.tier;
                *particle = Particle::random_with_tier(&mut self.rng, max_radius * 0.8, max_radius, tier);
            } else if particle.radius > max_radius * 1.2 {
                // Keep particles in bounds
                particle.radius = max_radius;
            }
        }
    }
    
    // Synchronize visual particle count with owned particles (max 200)
    // Distributes particles across tiers proportionally
    fn sync_particle_count(&mut self) {
        let total = self.game_state.total_particles_owned();
        let total_value = total.mantissa * 10_f64.powi(total.exponent);
        let target_count = (total_value as usize).min(200);
        
        let (_min_radius, max_radius) = self.radius_bounds();
        
        // Calculate how many particles of each tier to show
        let mut tier_counts = [0usize; 8];
        if total_value > 0.0 {
            for tier in 0..8 {
                let tier_owned = self.game_state.get_tier_particles(tier);
                let tier_value = tier_owned.mantissa * 10_f64.powi(tier_owned.exponent);
                let proportion = tier_value / total_value;
                tier_counts[tier] = (proportion * target_count as f64).round() as usize;
            }
        }
        
        // Rebuild particle list with correct tier distribution
        self.particles.clear();
        for tier in 0..8 {
            for _ in 0..tier_counts[tier] {
                self.particles.push(Particle::random_with_tier(&mut self.rng, max_radius * 0.8, max_radius, tier));
            }
        }
    }

    fn radius_bounds(&self) -> (f32, f32) {
        Layout::compute(self)
            .map(|layout| {
                let base = layout.content_width.min(layout.content_height) as f32;
                let max_radius = (base / 2.2).max(10.0);
                // Event horizon is at ~18% of max radius, keep min at ~15% for safety
                let min_radius = (max_radius * 0.15).max(5.0);
                (min_radius, max_radius)
            })
            .unwrap_or((8.0, 50.0))
    }

    fn current_view(&self) -> View {
        self.menu_items
            .get(self.selected_index)
            .map(|item| item.view)
            .unwrap_or(View::BlackHole)
    }

    pub fn sidebar_width(&self, total_width: u16) -> u16 {
        let mut width = if total_width <= 30 {
            std::cmp::max(10, total_width / 2)
        } else if total_width <= 50 {
            16
        } else if total_width <= 70 {
            20
        } else if total_width <= 100 {
            24
        } else {
            28
        };

        let max_allowed = total_width.saturating_sub(20);
        if max_allowed > 12 && width > max_allowed {
            width = max_allowed;
        }
        width = width.min(total_width.saturating_sub(6));
        width.max(10)
    }
}
