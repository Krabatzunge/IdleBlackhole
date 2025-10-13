# Project Structure Overview

## Directory Tree
```
IdleBlackhole/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── CODE_STRUCTURE.md          ← Architecture documentation
├── UI_IMPROVEMENTS.md          ← UI enhancement details
├── VISUAL_IMPROVEMENTS.md      ← Black hole rendering details
├── QUICK_REFERENCE.md          ← Quick reference guide
│
└── crates/
    └── game-terminal/
        ├── Cargo.toml
        └── src/
            ├── main.rs              ← Entry point (30 lines)
            ├── app.rs               ← Main app logic (275 lines)
            ├── theme.rs             ← Colors & style (114 lines)
            ├── particle.rs          ← Particle physics (94 lines)
            ├── view.rs              ← View definitions (11 lines)
            ├── layout.rs            ← Layout calculations (45 lines)
            ├── black_hole.rs        ← Rendering engine (334 lines)
            │
            └── ui/                  ← UI Components
                ├── mod.rs           ← Module exports (3 lines)
                ├── title.rs         ← Title bar (55 lines)
                ├── sidebar.rs       ← Sidebar menu (116 lines)
                └── status.rs        ← Status bar (78 lines)
```

## Module Dependency Graph

```
main.rs
  └─> App::new() & App::run()
       │
       ├─> theme.rs (colors)
       ├─> particle.rs (physics)
       ├─> view.rs (menu structure)
       ├─> layout.rs (screen dimensions)
       │
       └─> render()
            ├─> ui::title::render_title()
            ├─> ui::sidebar::render_sidebar()
            ├─> ui::status::render_status_bar()
            │
            └─> match current_view()
                 ├─> black_hole::render_black_hole()
                 └─> black_hole::render_placeholder()
```

## Data Flow

```
User Input
    ↓
handle_input() ─→ Update selected_index/view
    ↓
update() ──────→ Update particle positions/physics
    ↓
render()
    ├─> Layout::compute() ──→ Calculate screen dimensions
    │
    ├─> Fill background
    │
    ├─> Render UI components
    │   ├─> Title bar (top)
    │   ├─> Sidebar (left)
    │   └─> Status bar (bottom)
    │
    └─> Render main content
        └─> Black hole or placeholder
            ├─> Event horizon
            ├─> Photon sphere
            ├─> Glow layers
            ├─> Sorted particles
            └─> Hawking radiation
    ↓
Display to terminal
```

## Component Relationships

```
┌─────────────────────────────────────────┐
│           Terminal (main.rs)            │
│  • Setup/teardown                       │
│  • Module declarations                  │
└────────────────┬────────────────────────┘
                 │
                 ↓
┌─────────────────────────────────────────┐
│            App (app.rs)                 │
│  • State management                     │
│  • Game loop                            │
│  • Orchestration                        │
└─┬──────┬──────┬──────┬──────┬───────┬──┘
  │      │      │      │      │       │
  ↓      ↓      ↓      ↓      ↓       ↓
┌───┐ ┌────┐ ┌────┐ ┌────┐ ┌────┐ ┌────┐
│Thm│ │Part│ │View│ │Lyot│ │ UI │ │ BH │
└───┘ └────┘ └────┘ └────┘ └─┬──┘ └────┘
                               │
                      ┌────────┼────────┐
                      ↓        ↓        ↓
                   ┌─────┐ ┌──────┐ ┌──────┐
                   │Title│ │Sidebar│ │Status│
                   └─────┘ └───────┘ └──────┘
```

Legend:
- Thm = theme.rs
- Part = particle.rs
- View = view.rs
- Lyot = layout.rs
- UI = ui/ directory
- BH = black_hole.rs

## File Sizes (Approximate)

```
Small (< 50 lines):
├── ui/mod.rs              3 lines   ███
├── view.rs               11 lines   ███████
└── main.rs               30 lines   ████████████████

Medium (50-150 lines):
├── layout.rs             45 lines   ███████████████████
├── ui/title.rs           55 lines   ████████████████████████
├── ui/status.rs          78 lines   ███████████████████████████████
├── particle.rs           94 lines   ████████████████████████████████████
├── theme.rs             114 lines   ████████████████████████████████████████████
└── ui/sidebar.rs        116 lines   ████████████████████████████████████████████

Large (150+ lines):
├── app.rs               275 lines   ████████████████████████████████████████████████████████████████████████████████████████████████
└── black_hole.rs        334 lines   ████████████████████████████████████████████████████████████████████████████████████████████████████████████████
```

## Clean Architecture Benefits

### Before (916 lines in one file)
- 😰 Hard to navigate
- 🔍 Difficult to find specific code
- 🐛 Changes affect everything
- 📚 Steep learning curve

### After (Modular structure)
- ✅ Easy to navigate by feature
- 🎯 Clear separation of concerns
- 🔧 Change one thing at a time
- 📖 Self-documenting structure
- 🚀 Ready for team development
- 🧪 Testable components

## Quick Navigation Guide

**Want to change colors?** → `theme.rs`
**Want to modify particle behavior?** → `particle.rs`
**Want to adjust the black hole rendering?** → `black_hole.rs`
**Want to modify the title bar?** → `ui/title.rs`
**Want to adjust menu items?** → `view.rs` + `app.rs`
**Want to change keyboard controls?** → `app.rs` (handle_input)
**Want to add a new view?** → `view.rs` + `app.rs` + render function

The structure makes it obvious where to look! 🎉
