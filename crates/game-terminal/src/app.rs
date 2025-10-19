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
use crate::view::{MenuItem, View};
use crate::discord_presence::DiscordState;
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
        //let research_tree = crate::data::research::create_initial_research_tree();
        
        let mut research_view = ResearchTreeView::new();
        research_view.initialize(&game_state.research_tree);
        
        // Initialize Discord Rich Presence
        let discord_client_id = "1428758738759848066";
        let mut discord = DiscordState::new();
        
        // Try to connect and set initial presence
        let discord_state = match discord.connect(discord_client_id) {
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
        while self.running {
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

        // Render UI components to buffer (now with click registration)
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
            View::Upgrades => {
                black_hole::render_placeholder(buffer, layout, "Upgrade bay coming soon.")
            }
            View::GalaxyMap => {
                black_hole::render_placeholder(buffer, layout, "Galaxy map intel unavailable.")
            }
        }
    }

    fn handle_input(&mut self) -> io::Result<()> {
        if event::poll(Duration::from_millis(60))? {
            match event::read()? {
                Event::Mouse(mouse_event) => {
                    // Handle mouse events
                    if let MouseEventKind::Down(MouseButton::Left) = mouse_event.kind {
                        // Get the action from click handler
                        if let Some(action) = self.click_handler.handle_click(mouse_event.column, mouse_event.row) {
                            // Execute the action
                            self.execute_action(action)?;
                        }
                    }
                }
                Event::Key(KeyEvent { code, .. }) => {
                    // Handle quit dialog input separately
                    if self.show_quit_dialog {
                    match code {
                        KeyCode::Char('y') | KeyCode::Char('Y') => {
                            // Confirm quit
                            self.running = false;
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                            // Cancel quit
                            self.show_quit_dialog = false;
                        }
                        _ => {}
                    }
                    return Ok(());
                }
                
                // Normal input handling
                match code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        // Show quit confirmation dialog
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
                    // Research Lab navigation - WASD
                    KeyCode::Char('w') | KeyCode::Char('W') => {
                        if self.current_view() == View::Research {
                            self.research_view.move_selection(&self.game_state.research_tree, ui::research::Direction::Up);
                            self.research_view.update_camera(&self.game_state.research_tree);
                        }
                    }
                    KeyCode::Char('a') | KeyCode::Char('A') => {
                        if self.current_view() == View::Research {
                            self.research_view.move_selection(&self.game_state.research_tree, ui::research::Direction::Left);
                            self.research_view.update_camera(&self.game_state.research_tree);
                        }
                    }
                    KeyCode::Char('s') | KeyCode::Char('S') => {
                        if self.current_view() == View::Research {
                            self.research_view.move_selection(&self.game_state.research_tree, ui::research::Direction::Down);
                            self.research_view.update_camera(&self.game_state.research_tree);
                        }
                    }
                    KeyCode::Char('d') | KeyCode::Char('D') => {
                        if self.current_view() == View::Research {
                            self.research_view.move_selection(&self.game_state.research_tree, ui::research::Direction::Right);
                            self.research_view.update_camera(&self.game_state.research_tree);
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
                        // Upgrade black hole
                        if self.current_view() == View::BlackHole {
                            self.game_state.upgrade_blackhole();
                        }
                    }
                    KeyCode::Char('r') | KeyCode::Char('R') => {
                        // Collect matter (prestige/reset)
                        if self.current_view() == View::BlackHole {
                            if self.game_state.can_collect_matter() && self.game_state.research_tree.is_unlocked("first_conversion") {
                                self.game_state.collect_matter();
                                // Sync particle count after reset
                                self.sync_particle_count();
                            }
                        }
                    }
                    KeyCode::Char('c') | KeyCode::Char('C') => {
                        // Manual click for energy
                        if self.current_view() == View::BlackHole {
                            use crate::state::big_number::BigNumber;
                            self.game_state.add_energy(BigNumber::from_f64(1.0));
                        }
                    }
                    KeyCode::Char(' ') => {
                        // Purchase research node
                        if self.current_view() == View::Research {
                            if let Some(selected_id) = &self.research_view.selected_node_id.clone() {
                                if let Some(node) = self.game_state.research_tree.get_node(selected_id) {
                                    // Check if we can unlock
                                    if !node.unlocked && self.game_state.research_tree.can_unlock_node(selected_id) {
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
                                            self.game_state.research_tree.unlock_node(selected_id);
                                        }
                                    }
                                }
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
                if self.current_view() == View::Research {
                    // Get node info
                    if let Some(node) = self.game_state.research_tree.nodes.get(&node_id) {
                        if !node.unlocked {
                            let node_cost = node.cost.clone();
                            let node_currency = node.currency;
                            
                            // Check if can afford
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
                                self.game_state.research_tree.unlock_node(&node_id);
                            }
                        }
                    }
                }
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
                // User clicked Yes in quit dialog
                self.running = false;
            }
            GameAction::CancelQuit => {
                // User clicked No in quit dialog
                self.show_quit_dialog = false;
            }
        }
        Ok(())
    }

    fn update(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        
        // Update time-based feeding system
        let now = std::time::Instant::now();
        let delta = now.duration_since(self.last_update_time).as_secs_f64();
        self.last_update_time = now;
        
        self.game_state.update_feeding(delta);
        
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
            particle.angle += particle.angular_velocity;
            if particle.angle > 2.0 * PI {
                particle.angle -= 2.0 * PI;
            }

            // Particles gradually spiral inward (accretion)
            particle.radius *= 0.992;

            // As particles get closer, they orbit faster (conservation of angular momentum)
            particle.angular_velocity *= 1.002;

            // Update brightness pulsing
            particle.brightness = (particle.brightness + 0.05).min(1.0);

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
    
    /// Synchronize visual particle count with owned particles (max 200)
    /// Distributes particles across tiers proportionally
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
