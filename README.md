# Idle Blackhole - Terminal Game

A terminal-based game built with Rust and crossterm.

## Structure

This is a Cargo workspace containing:
- `crates/game-cli` - CLI utilities (placeholder)
- `crates/game-terminal` - Main terminal game application

## Running the Terminal Game

```bash
cargo run -p game-terminal
```

## Terminal Application Architecture

The terminal game is structured with:
- **`main.rs`** - Entry point that handles terminal setup/teardown and runs the app
- **`app.rs`** - Main application logic including:
  - Rendering loop
  - Input handling
  - Game state updates

## Controls

- **Arrow keys** or **WASD** - Move the player (◉)
- **Q** or **ESC** - Quit the game

## Features

The terminal application uses `crossterm` which provides:
- ✅ Cross-platform terminal manipulation
- ✅ Raw mode for direct input handling
- ✅ Alternate screen buffer (preserves your terminal)
- ✅ Full creative freedom - no opinionated UI framework
- ✅ Direct access to colors, cursor positioning, and input events

## Extending the Game

The `App` struct in `app.rs` contains:
- `render()` - Draw to the terminal
- `handle_input()` - Process keyboard events
- `update()` - Update game state each tick

You can easily extend this with:
- More game objects and entities
- Game logic and mechanics
- Additional screens/menus
- Animation and effects
- Sound (via separate crate)

## Why crossterm?

Crossterm was chosen over ratatui because:
- More creative freedom - you control everything
- Less opinionated - no widget system to work around
- Direct terminal manipulation
- Perfect for custom game rendering
- Smaller learning curve for custom UIs
