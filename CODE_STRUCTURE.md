# Code Structure Documentation

The codebase has been refactored into a clean, modular architecture for better maintainability and organization.

## Module Structure

```
crates/game-terminal/src/
├── main.rs              # Entry point - terminal setup and teardown
├── app.rs               # Main application logic and state management
├── theme.rs             # Color constants and theme definitions
├── particle.rs          # Particle struct and physics
├── view.rs              # View enum and MenuItem definitions
├── layout.rs            # Screen layout calculations
├── black_hole.rs        # Black hole and placeholder rendering
└── ui/                  # UI rendering modules
    ├── mod.rs           # UI module exports
    ├── title.rs         # Title bar rendering
    ├── sidebar.rs       # Sidebar menu rendering
    └── status.rs        # Status bar rendering
```

## Module Responsibilities

### `main.rs`
- Terminal initialization and cleanup
- Raw mode enable/disable
- Alternate screen buffer management
- Module declarations
- Entry point that creates and runs the App

### `app.rs` (275 lines, down from 916!)
**Purpose**: Core application state and game loop

**Contains**:
- `App` struct with game state
- `new()` - initialization
- `run()` - main game loop
- `render()` - orchestrates all rendering
- `update()` - updates particle physics
- `handle_input()` - keyboard input processing
- Helper methods for layout and view management

**Key Features**:
- Manages 200 particles for the accretion disk
- Handles menu navigation
- Coordinates rendering of all UI components
- Physics simulation for particle movement

### `theme.rs`
**Purpose**: Central color and style definitions

**Contains**:
- Particle appearance constants (chars for inner/mid/outer disk)
- Color gradients (hot core → warm → mid → outer disk)
- UI colors (title, sidebar, divider, status bar, content)
- Deep space theme palette

**Benefits**:
- Single source of truth for all colors
- Easy to create theme variations
- Clear separation of visual design from logic

### `particle.rs`
**Purpose**: Particle physics and appearance

**Contains**:
- `Particle` struct with position, velocity, appearance
- `random()` - creates new particles with realistic physics
- `appearance_for_radius()` - assigns colors/glyphs based on distance
- `update_appearance()` - refreshes particle look as it moves

**Physics**:
- Keplerian orbital mechanics (closer = faster)
- Temperature-based appearance
- Accretion disk simulation

### `view.rs`
**Purpose**: View management types

**Contains**:
- `View` enum (BlackHole, Research, Upgrades, GalaxyMap)
- `MenuItem` struct linking labels to views

**Simple but Important**:
- Defines available screens
- Type-safe view switching
- Easy to add new views

### `layout.rs`
**Purpose**: Screen space calculations

**Contains**:
- `Layout` struct with all UI dimensions
- `compute()` - calculates layout from terminal size
- Helper methods for boundaries

**Handles**:
- Responsive sidebar sizing
- Content area dimensions
- Status bar positioning
- Dynamic terminal resizing

### `black_hole.rs`
**Purpose**: Main visualization rendering

**Contains**:
- `render_black_hole()` - complete accretion disk visualization
- `draw_circle()` - helper for event horizon and glow rings
- `render_placeholder()` - decorative messages for other views

**Visual Features**:
- Event horizon rendering
- Photon sphere glow
- Accretion disk layers
- Particle depth sorting
- Hawking radiation sparkles
- Placeholder screens with decorative frames

### `ui/` Directory
Modular UI components that can be rendered independently.

#### `ui/title.rs`
- Title bar with icon and decorative stars
- Color-coded sections
- Dynamic width handling

#### `ui/sidebar.rs`
- Menu item rendering
- Selection highlighting with ▶ icon
- Dynamic divider glow effect

#### `ui/status.rs`
- Keyboard shortcut display
- Tick counter
- Left/right justified layout

## Benefits of This Structure

### 1. **Maintainability**
- Each file has a single, clear responsibility
- Easy to find and modify specific features
- Reduced cognitive load when reading code

### 2. **Modularity**
- UI components are independent
- Can test rendering components separately
- Easy to swap implementations

### 3. **Scalability**
- Adding new views: just add to `view.rs` and create render function
- New UI components: add to `ui/` directory
- New particle types: extend `particle.rs`

### 4. **Reusability**
- Theme can be easily swapped
- UI components can be reused in other views
- Layout logic is centralized

### 5. **Readability**
- Main `app.rs` is now ~275 lines (down from 916!)
- Each module is focused and understandable
- Clear import structure shows dependencies

## Adding New Features

### New View
1. Add variant to `View` enum in `view.rs`
2. Add `MenuItem` in `app.rs` initialization
3. Add match arm in `render_main_content()`
4. Create rendering function in `black_hole.rs` or new module

### New UI Component
1. Create file in `ui/` directory
2. Add to `ui/mod.rs`
3. Implement render function
4. Call from `app.rs` render loop

### New Theme
1. Copy `theme.rs` to `theme_dark.rs` (or similar)
2. Modify color constants
3. Feature flag or runtime selection

### New Particle Effect
1. Extend `Particle` struct in `particle.rs`
2. Add physics in `update()` method
3. Modify rendering in `black_hole.rs`

## File Size Comparison

**Before Refactoring**:
- `app.rs`: 916 lines (everything in one file)

**After Refactoring**:
- `app.rs`: ~275 lines (-70%)
- `theme.rs`: 114 lines
- `particle.rs`: 94 lines
- `view.rs`: 11 lines
- `layout.rs`: 45 lines
- `black_hole.rs`: 334 lines
- `ui/title.rs`: 55 lines
- `ui/sidebar.rs`: 116 lines
- `ui/status.rs`: 78 lines
- `ui/mod.rs`: 3 lines

**Total**: ~1,125 lines (distributed across 10 files)

The slight increase in total line count comes from:
- Module declarations and imports
- Better spacing and organization
- More documentation-friendly structure

The benefits far outweigh the small increase in total lines!

## Testing Strategy

With this modular structure, you can now:
- Unit test particle physics separately
- Test layout calculations independently
- Mock UI rendering for integration tests
- Test view switching logic in isolation

## Future Improvements

Potential next steps for the architecture:
1. Create `physics/` module for game mechanics
2. Add `state/` module for save/load functionality
3. Separate `renderer/` trait for different backends
4. Add `assets/` module for configuration files
5. Create `systems/` for entity-component-system architecture

## Conclusion

The refactored codebase is:
- ✅ More maintainable
- ✅ Easier to understand
- ✅ Better organized
- ✅ Ready for expansion
- ✅ Professional quality

Each module has a clear purpose, dependencies are explicit, and the code is ready for your next features!
