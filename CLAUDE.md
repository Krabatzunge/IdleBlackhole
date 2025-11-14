# CLAUDE.md - AI Assistant Guide for Idle Blackhole

## Project Overview

**Idle Blackhole** is an incremental terminal-based game written in Rust where players harness the power of energy and matter to build a cosmic empire. The game features particle generation, research trees, chemistry/crafting systems, and Discord Rich Presence integration.

### Key Features
- **8-tier Particle System**: Players purchase and manage particles that generate energy over time
- **Research Tree**: Unlockable nodes that provide bonuses and unlock new game mechanics
- **Chemistry System**: Craft elements through recipes with time-based progression
- **Discord Rich Presence**: Optional Discord integration showing game progress
- **Custom BigNumber System**: Handles arbitrarily large numbers (up to ~10^308)
- **Efficient Rendering**: Double-buffered rendering system that minimizes terminal redraws

## Technology Stack

- **Language**: Rust 2021 Edition
- **Build System**: Cargo (workspace structure)
- **Terminal UI**: `crossterm` (v0.28) - cross-platform terminal manipulation
- **Async Runtime**: `tokio` (v1.48.0) - for Discord integration
- **Random**: `rand` (v0.8) - particle simulation
- **Time**: `chrono` (v0.4.42) - timestamps and duration tracking
- **Discord**: `discord-rich-presence` (v1.0.0)
- **Environment**: `dotenvy` (v0.15) - .env file support

## Repository Structure

```
/home/user/IdleBlackhole/
├── Cargo.toml              # Workspace manifest
├── Cargo.lock              # Dependency lock file
├── README.md               # User-facing documentation
├── .env.example            # Example environment configuration
├── .gitignore              # Git ignore rules (/target, .env)
└── crates/
    └── game-terminal/      # Main game crate
        ├── Cargo.toml      # Crate manifest
        └── src/
            ├── main.rs                    # Entry point: terminal setup & cleanup
            ├── app.rs                     # Main app struct, game loop, input handling
            ├── layout.rs                  # Screen layout calculations
            ├── theme.rs                   # Color schemes and styling
            ├── view.rs                    # View/MenuItem definitions
            ├── typo.rs                    # Typography utilities
            ├── discord_presence.rs        # Discord Rich Presence integration
            ├── data/                      # Game data structures
            │   ├── mod.rs
            │   ├── particle.rs            # Particle tiers, costs, requirements
            │   ├── research.rs            # Research tree nodes and logic
            │   ├── chemistry.rs           # Chemistry recipes and crafting
            │   ├── element.rs             # Element types (H, He, C, N, O, etc.)
            │   └── currency.rs            # Currency types (Energy, Matter)
            ├── state/                     # Game state management
            │   ├── mod.rs
            │   ├── game_state.rs          # Main game state struct
            │   ├── big_number.rs          # Large number representation
            │   └── static_state.rs        # Game constants and configuration
            ├── rendering/                 # Rendering system
            │   ├── mod.rs
            │   ├── buffered_renderer.rs   # Double-buffered terminal renderer
            │   ├── frame_buffer.rs        # Frame buffer for UI composition
            │   ├── cell.rs                # Terminal cell representation
            │   └── draw_utils.rs          # Drawing utilities (rect, text, etc.)
            ├── input/                     # Input handling
            │   ├── mod.rs
            │   ├── click_handler.rs       # Mouse click region tracking
            │   └── [GameAction enum]      # Game action definitions
            └── ui/                        # UI components
                ├── mod.rs
                ├── title.rs               # Title bar
                ├── sidebar.rs             # Navigation sidebar
                ├── status.rs              # Status bar (bottom)
                ├── quit_dialog.rs         # Quit confirmation dialog
                ├── blackhole/             # Black Hole view
                │   ├── mod.rs
                │   ├── black_hole.rs      # Main black hole rendering
                │   └── particle.rs        # Visual particle simulation
                ├── research/              # Research Lab view
                │   ├── mod.rs
                │   └── tree_view.rs       # Research tree visualization
                └── chemistry/             # Chemistry Lab view
                    ├── mod.rs
                    ├── chemistry_lab.rs   # Main chemistry UI
                    └── chemistry_view.rs  # Chemistry view state
```

## Architecture & Core Concepts

### 1. Main Application Loop (`app.rs`)

The `App` struct orchestrates the entire game:

```rust
pub struct App {
    running: bool,
    tick: u64,                          // Frame counter for animations
    menu_items: Vec<MenuItem>,          // Navigation menu
    selected_index: usize,              // Currently selected menu item
    particles: Vec<Particle>,           // Visual particles (max 200)
    rng: StdRng,                        // Seeded RNG for particles
    game_state: GameState,              // Game data
    research_view: ResearchTreeView,    // Research UI state
    chemistry_view: ChemistryView,      // Chemistry UI state
    discord: Option<DiscordState>,      // Discord integration
    show_quit_dialog: bool,             // Quit confirmation
    renderer: BufferedRenderer,         // Double-buffered renderer
    click_handler: ClickHandler,        // Mouse click regions
}
```

**Game Loop** (~60 FPS):
1. **Render**: Compose UI to frame buffer, flush only changes to terminal
2. **Handle Input**: Process keyboard/mouse events, execute actions
3. **Update**: Update game state (feeding, crafting), particle physics, Discord presence

### 2. State Management (`state/`)

#### GameState (`game_state.rs`)
- Holds all game data: energy, matter, particles (8 tiers), elements (10 types)
- Research tree and chemistry tree
- Feeding system (time-based energy generation)
- Black hole upgrades (level, multiplier)
- Active recipe crafting progress

#### BigNumber (`big_number.rs`)
- Custom number representation: `mantissa` (1.0-10.0) × 10^`exponent`
- Supports operations: add, subtract, multiply, divide, power
- Formatted display (e.g., "1.23e45" or "1.23M")
- Critical for handling exponential growth in idle games

#### Static State (`static_state.rs`)
- Game constants (feeding intervals, conversion rates, research bonuses)
- Centralized configuration for game balance

### 3. Data Models (`data/`)

#### Particle System (`particle.rs`)
- 8 tiers with increasing power and cost
- Each tier has: glyph, color, base cost, energy generation, cost multiplier
- Requirements: previous tier particle counts
- Locks: research prerequisites

#### Research Tree (`research.rs`)
- Graph structure with nodes and dependencies
- Each node: id, name, description, icon (5×2 grid), cost, currency type
- Visual position for UI layout `(column, row)`
- Children references for tree navigation

#### Chemistry System (`chemistry.rs`)
- Recipes with inputs (elements, energy, matter) and outputs (elements)
- Craft time and prerequisites
- Active recipe tracking with progress
- 10 element types: H, He, C, N, O, Ne, Mg, Si, S, Fe

### 4. Rendering System (`rendering/`)

**Double-Buffered Rendering**:
- `BufferedRenderer`: Manages two frame buffers (front/back)
- `FrameBuffer`: 2D grid of `Cell` structs (character, fg color, bg color)
- Compares frames and writes only changed cells to terminal
- **Critical for performance**: Avoids flickering and minimizes I/O

**Drawing Utilities** (`draw_utils.rs`):
- `draw_rect()`: Filled rectangles
- `draw_text()`: Colored text with alignment
- `draw_border()`: Box drawing characters
- `draw_progress_bar()`: Visual progress indicators

### 5. Input System (`input/`)

#### Click Handler (`click_handler.rs`)
- Registers clickable regions with associated `GameAction`
- Handles mouse clicks by checking regions
- Frame-based: cleared each frame, rebuilt during render

#### Input Flow
1. Crossterm event polling (keyboard/mouse)
2. If quit dialog: handle Y/N/Esc
3. Otherwise: dispatch to view-specific handlers
4. Mouse clicks → `click_handler.handle_click()` → `execute_action()`

#### Key Bindings
- **Navigation**: Up/Down (or k/j), Home, End
- **Quit**: q or Esc (shows confirmation)
- **Black Hole View**: 1-8 (buy particles), b (upgrade), r (collect matter), c (debug energy)
- **Research Lab**: w/a/s/d (navigate tree), Space (unlock node)
- **Chemistry Lab**: w/a/s/d (navigate recipes), Space (start crafting)

### 6. UI Components (`ui/`)

**Views** (`view.rs`):
- `BlackHole`: Main game view with particle visualization
- `Research`: Research tree navigation
- `Chemistry`: Chemistry lab with recipes
- `Upgrades`: (placeholder)
- `GalaxyMap`: (placeholder)

**Layout** (`layout.rs`):
- Dynamic layout calculation based on terminal size
- Sidebar, content area, title bar, status bar
- Responsive to terminal resizing

**UI Modules**:
- `sidebar`: Navigation menu with clickable items
- `title`: Shows active view name
- `status`: Bottom bar with tick counter and session duration
- `quit_dialog`: Confirmation overlay

## Development Workflows

### Building & Running

```bash
# Build the project
cargo build

# Run in development mode
cargo run

# Build optimized release
cargo build --release

# Run release version
cargo run --release

# Check for errors without building
cargo check

# Run tests (if any)
cargo test

# Clean build artifacts
cargo clean
```

### Environment Configuration

1. Copy `.env.example` to `.env`
2. Get Discord Client ID from https://discord.com/developers/applications
3. Set `DISCORD_CLIENT_ID=your_id_here`
4. Discord integration is optional (gracefully degrades if unavailable)

### Common Development Tasks

#### Adding a New Particle Tier
1. Update `PARTICLE_TIERS` array in `data/particle.rs`
2. Add field to `GameState` (e.g., `particles_tier9`)
3. Update `get_tier_particles()` and `get_tier_particles_mut()`
4. Update rendering in `ui/blackhole/black_hole.rs`
5. Update keybindings in `app.rs` input handler

#### Adding a Research Node
1. Add node creation in `create_initial_research_tree()` in `data/research.rs`
2. Define position, cost, currency, icon pattern
3. Add to parent node's children
4. Implement effects in game logic (check `is_unlocked()` where needed)

#### Adding a Chemistry Recipe
1. Define recipe in `create_initial_chemistry_tree()` in `data/chemistry.rs`
2. Set inputs (elements, energy, matter), output, craft time
3. Add prerequisites (other recipe IDs)
4. Handle output in `update_crafting_progress()` in `app.rs`

#### Adding a New View
1. Add variant to `View` enum in `view.rs`
2. Add `MenuItem` to `App::new()` in `app.rs`
3. Create UI module in `ui/`
4. Add render case in `render_main_content_static()`
5. Add input handling cases in `handle_input()`

### Code Style & Conventions

1. **Rust Idioms**: Follow standard Rust conventions (rustfmt, clippy)
2. **Error Handling**: Use `Result<T, E>` for I/O operations, `Option<T>` for nullable values
3. **Borrowing**: Minimize mutable borrows, prefer immutable references
4. **Modules**: One module per major feature, expose public API via `mod.rs`
5. **Constants**: Define in `static_state.rs` for easy tuning
6. **Comments**: Explain "why" not "what", document public APIs
7. **Commits**: Use conventional commits (feat:, fix:, docs:, refactor:, etc.)

### Performance Considerations

1. **Frame Rate**: Target ~60 FPS (16ms per frame)
2. **Rendering**: Only redraw changed cells (double buffering)
3. **Particle Count**: Cap visual particles at 200 (proportional distribution)
4. **Input Polling**: Consume all events with 0ms timeout to prevent mouse move flooding
5. **BigNumber**: Avoid frequent conversions, keep normalized
6. **Discord Updates**: Throttle to every 2 seconds

### Testing Strategy

1. **Manual Testing**: Play through progression paths
2. **BigNumber Tests**: Verify arithmetic operations
3. **Particle Costs**: Check exponential growth
4. **Research Prerequisites**: Validate dependency chains
5. **Terminal Resizing**: Test at various sizes (minimum ~30x20)

## Common Pitfalls & Solutions

### Issue: Terminal Flickering
- **Cause**: Excessive terminal writes
- **Solution**: Use double buffering (already implemented)

### Issue: Mouse Events Flooding
- **Cause**: `MouseEventKind::Moved` events fill queue
- **Solution**: Poll with 0ms timeout and consume all events (implemented)

### Issue: Large Number Display
- **Cause**: Scientific notation for small exponents
- **Solution**: Format with suffixes (K, M, B, T) in `BigNumber::fmt()`

### Issue: Research Tree Navigation
- **Cause**: Off-screen nodes after movement
- **Solution**: Update camera in `ResearchTreeView::update_camera()` after moves

### Issue: Crafting Not Starting
- **Cause**: Prerequisites not met or resources unavailable
- **Solution**: Check `prerequisites_met()` and `can_afford()` before deducting

### Issue: Discord Connection Fails
- **Cause**: Discord not running or invalid client ID
- **Solution**: Gracefully handle connection failure, continue without Discord

## File Organization Best Practices

### When Adding Features
1. **Data structures** → `data/` (if new game mechanic)
2. **Game state** → `state/game_state.rs` (add fields and methods)
3. **UI rendering** → `ui/<view>/` (create module if new view)
4. **Input handling** → `app.rs::handle_input()` (add keybindings)
5. **Click actions** → `input/click_handler.rs` (define `GameAction`)

### Module Dependencies
- `main.rs` → `app.rs` (minimal, just entry point)
- `app.rs` → All subsystems (rendering, input, ui, state)
- `ui/*` → `state/`, `data/`, `rendering/` (read-only access)
- `state/game_state.rs` → `data/` (for types and calculations)
- Avoid circular dependencies (use trait objects if needed)

## Recent Changes (From Git Log)

- **[25fce9b]** feat: Implement chemistry system with recipes and crafting mechanics
- **[8479592]** docs: Update README.md with game title and keybinds
- **[955c594]** feat: Move Discord Rich Presence client ID to environment configuration
- **[c177198]** feat: Implement frame rate limiter and refactor research unlocking logic
- **[aa7d675]** feat: Implement clickable regions for UI interactions
- **[060265d]** Refactor rendering system to use frame buffers for efficient drawing
- **[9fddd15]** Refactor codebase into modular architecture (10 focused files)
- **[cea3d88]** Add Discord Rich Presence integration and quit confirmation dialog

## AI Assistant Guidelines

### When Making Changes
1. **Understand Context**: Read related files before modifying
2. **Maintain Consistency**: Follow existing patterns (naming, structure, style)
3. **Test Incrementally**: Build and test after each logical change
4. **Preserve Functionality**: Don't break existing features
5. **Document Decisions**: Add comments explaining non-obvious choices
6. **Check Dependencies**: Update imports if moving/renaming modules

### Code Review Checklist
- [ ] Compiles without warnings (`cargo build`)
- [ ] Follows Rust conventions (run `cargo clippy`)
- [ ] No unwrap() on Results (handle errors properly)
- [ ] BigNumber operations normalized
- [ ] UI updates handled in render, not update
- [ ] Input actions properly dispatched
- [ ] Terminal size changes handled
- [ ] Discord integration remains optional
- [ ] Performance impact minimal (no blocking operations in game loop)
- [ ] Comments added for complex logic

### Debugging Tips
1. **Terminal Issues**: Check `crossterm::terminal::size()` calls
2. **Rendering Bugs**: Inspect `FrameBuffer` contents before flush
3. **Input Not Working**: Verify `event::poll()` and event matching
4. **State Bugs**: Print GameState fields (implement Debug or custom display)
5. **BigNumber Errors**: Check mantissa normalization and exponent overflow
6. **Research Tree**: Verify parent-child relationships in tree initialization
7. **Crafting Stuck**: Check `active_recipe` and `crafting_progress` values

## Future Enhancements (Potential)

- **Save/Load System**: Serialize GameState to file
- **More Views**: Implement Upgrades and GalaxyMap
- **Achievements**: Track milestones and award bonuses
- **Prestige System**: Reset with permanent bonuses
- **Sound Effects**: Optional audio feedback (via external crate)
- **Configuration File**: User preferences for keybindings, colors
- **Multiplayer**: Leaderboards or shared progress (ambitious)
- **Mobile Support**: Terminal emulator compatibility

## Resources

- **Crossterm Docs**: https://docs.rs/crossterm/
- **Rust Book**: https://doc.rust-lang.org/book/
- **Cargo Book**: https://doc.rust-lang.org/cargo/
- **Discord Rich Presence**: https://discord.com/developers/docs/rich-presence/how-to

---

**Last Updated**: 2025-11-14 (based on commit 25fce9b)

**Codebase Complexity**: ~3,500 lines of Rust across 30+ files

**Maintenance Status**: Active development, modular architecture, well-structured for AI assistance
