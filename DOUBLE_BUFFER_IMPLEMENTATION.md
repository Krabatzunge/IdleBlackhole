# Double Buffer Rendering Implementation Plan

## Overview
Implement a double buffering system to eliminate flickering by only updating cells that have changed between frames. This approach is similar to how the `ratatui` crate achieves high-performance terminal rendering.

## Current Problem
- Full screen cleared and redrawn every frame with `Clear(ClearType::All)`
- Causes flickering in some terminals (especially slower ones)
- Wastes terminal I/O bandwidth
- Redraws static elements unnecessarily

## Solution Architecture

### Core Components

#### 1. Cell Structure
Represents a single terminal cell with all its display properties.

```rust
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub character: char,
    pub fg_color: Color,
    pub bg_color: Color,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            character: ' ',
            fg_color: Color::Reset,
            bg_color: Color::Reset,
        }
    }
}
```

#### 2. FrameBuffer Structure
2D buffer representing the entire terminal screen.

```rust
pub struct FrameBuffer {
    cells: Vec<Vec<Cell>>,  // [row][col]
    width: u16,
    height: u16,
}

impl FrameBuffer {
    pub fn new(width: u16, height: u16) -> Self {
        let cells = vec![vec![Cell::default(); width as usize]; height as usize];
        Self { cells, width, height }
    }
    
    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        self.cells = vec![vec![Cell::default(); width as usize]; height as usize];
    }
    
    pub fn set_cell(&mut self, x: u16, y: u16, cell: Cell) {
        if x < self.width && y < self.height {
            self.cells[y as usize][x as usize] = cell;
        }
    }
    
    pub fn get_cell(&self, x: u16, y: u16) -> Option<&Cell> {
        if x < self.width && y < self.height {
            Some(&self.cells[y as usize][x as usize])
        } else {
            None
        }
    }
    
    pub fn clear(&mut self) {
        for row in &mut self.cells {
            for cell in row {
                *cell = Cell::default();
            }
        }
    }
}
```

#### 3. BufferedRenderer
Manages frame buffers and differential rendering.

```rust
pub struct BufferedRenderer {
    current_frame: FrameBuffer,
    previous_frame: Option<FrameBuffer>,
    terminal_width: u16,
    terminal_height: u16,
}

impl BufferedRenderer {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            current_frame: FrameBuffer::new(width, height),
            previous_frame: None,
            terminal_width: width,
            terminal_height: height,
        }
    }
    
    pub fn resize(&mut self, width: u16, height: u16) {
        self.terminal_width = width;
        self.terminal_height = height;
        self.current_frame.resize(width, height);
        self.previous_frame = None; // Force full redraw after resize
    }
    
    pub fn get_current_frame_mut(&mut self) -> &mut FrameBuffer {
        &mut self.current_frame
    }
    
    pub fn flush(&mut self, stdout: &mut std::io::StdoutLock<'_>) -> io::Result<()> {
        // Compare and render differences
        self.render_diff(stdout)?;
        
        // Swap buffers
        self.previous_frame = Some(self.current_frame.clone());
        
        // Clear current frame for next render
        self.current_frame.clear();
        
        stdout.flush()
    }
    
    fn render_diff(&self, stdout: &mut std::io::StdoutLock<'_>) -> io::Result<()> {
        let mut last_fg = Color::Reset;
        let mut last_bg = Color::Reset;
        
        for y in 0..self.terminal_height {
            for x in 0..self.terminal_width {
                let current_cell = self.current_frame.get_cell(x, y).unwrap();
                
                // Check if this cell changed from previous frame
                let needs_update = if let Some(ref prev) = self.previous_frame {
                    prev.get_cell(x, y) != Some(current_cell)
                } else {
                    true // First frame, draw everything
                };
                
                if needs_update {
                    queue!(stdout, MoveTo(x, y))?;
                    
                    // Only update colors if they changed
                    if current_cell.fg_color != last_fg {
                        queue!(stdout, SetForegroundColor(current_cell.fg_color))?;
                        last_fg = current_cell.fg_color;
                    }
                    
                    if current_cell.bg_color != last_bg {
                        queue!(stdout, SetBackgroundColor(current_cell.bg_color))?;
                        last_bg = current_cell.bg_color;
                    }
                    
                    queue!(stdout, Print(current_cell.character))?;
                }
            }
        }
        
        queue!(stdout, ResetColor)?;
        Ok(())
    }
}
```

## Implementation Steps

### Phase 1: Core Infrastructure (1-2 hours)
**Files to create:**
- `crates/game-terminal/src/rendering/mod.rs` - Module declaration
- `crates/game-terminal/src/rendering/cell.rs` - Cell structure
- `crates/game-terminal/src/rendering/frame_buffer.rs` - FrameBuffer
- `crates/game-terminal/src/rendering/buffered_renderer.rs` - BufferedRenderer

**Tasks:**
1. Create new `rendering` module
2. Implement `Cell` with `PartialEq` and `Default`
3. Implement `FrameBuffer` with all core methods
4. Implement `BufferedRenderer` with diff logic
5. Add unit tests for buffer operations

### Phase 2: Drawing Utilities (1 hour)
**Create helper functions for common rendering tasks:**

```rust
// In rendering/draw_utils.rs
pub fn draw_char(buffer: &mut FrameBuffer, x: u16, y: u16, ch: char, fg: Color, bg: Color) {
    buffer.set_cell(x, y, Cell {
        character: ch,
        fg_color: fg,
        bg_color: bg,
    });
}

pub fn draw_string(buffer: &mut FrameBuffer, x: u16, y: u16, text: &str, fg: Color, bg: Color) {
    for (i, ch) in text.chars().enumerate() {
        draw_char(buffer, x + i as u16, y, ch, fg, bg);
    }
}

pub fn draw_rect(buffer: &mut FrameBuffer, x: u16, y: u16, width: u16, height: u16, ch: char, fg: Color, bg: Color) {
    for dy in 0..height {
        for dx in 0..width {
            draw_char(buffer, x + dx, y + dy, ch, fg, bg);
        }
    }
}

pub fn draw_box_border(
    buffer: &mut FrameBuffer,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    border_color: Color,
    bg_color: Color,
) {
    // Top
    draw_char(buffer, x, y, '╔', border_color, bg_color);
    for dx in 1..width - 1 {
        draw_char(buffer, x + dx, y, '═', border_color, bg_color);
    }
    draw_char(buffer, x + width - 1, y, '╗', border_color, bg_color);
    
    // Sides
    for dy in 1..height - 1 {
        draw_char(buffer, x, y + dy, '║', border_color, bg_color);
        draw_char(buffer, x + width - 1, y + dy, '║', border_color, bg_color);
    }
    
    // Bottom
    draw_char(buffer, x, y + height - 1, '╚', border_color, bg_color);
    for dx in 1..width - 1 {
        draw_char(buffer, x + dx, y + height - 1, '═', border_color, bg_color);
    }
    draw_char(buffer, x + width - 1, y + height - 1, '╝', border_color, bg_color);
}
```

### Phase 3: Integrate with App (2-3 hours)
**Modify `app.rs`:**

1. **Add BufferedRenderer to App struct:**
```rust
pub struct App {
    // ... existing fields ...
    renderer: BufferedRenderer,
}
```

2. **Initialize in `App::new()`:**
```rust
let (width, height) = crossterm::terminal::size()?;
let renderer = BufferedRenderer::new(width, height);
```

3. **Update `render()` method:**
```rust
fn render(&mut self) -> io::Result<()> {
    let layout = Layout::compute(self)?;
    
    // Check for terminal resize
    if let Ok((width, height)) = crossterm::terminal::size() {
        if width != self.renderer.terminal_width || height != self.renderer.terminal_height {
            self.renderer.resize(width, height);
        }
    }
    
    let buffer = self.renderer.get_current_frame_mut();
    
    // Render to buffer instead of stdout
    self.render_to_buffer(buffer, &layout)?;
    
    // Flush buffer (compares and writes only changes)
    let stdout = io::stdout();
    let mut stdout = stdout.lock();
    self.renderer.flush(&mut stdout)?;
    
    Ok(())
}
```

4. **Convert rendering functions to use buffer:**
   - Change signatures from `stdout: &mut StdoutLock` to `buffer: &mut FrameBuffer`
   - Replace `queue!()` calls with `draw_*()` helper functions
   - Remove all `Clear(ClearType::All)` calls
   - Remove all `ResetColor` calls (handled by renderer)

### Phase 4: Refactor Existing Renderers (3-4 hours)
**Files to update:**
- `ui/title.rs` - Convert to buffer-based rendering
- `ui/sidebar.rs` - Convert to buffer-based rendering
- `ui/status.rs` - Convert to buffer-based rendering
- `ui/blackhole/black_hole.rs` - Convert to buffer-based rendering
- `ui/research/tree_view.rs` - Convert to buffer-based rendering
- `app.rs::render_quit_dialog()` - Convert to buffer-based rendering

**Example conversion:**

**Before:**
```rust
pub fn render_title(
    stdout: &mut StdoutLock<'_>,
    layout: &Layout,
    active_label: &str,
) -> io::Result<()> {
    queue!(
        stdout,
        MoveTo(0, 0),
        SetBackgroundColor(TITLE_BG),
        SetForegroundColor(TITLE_TEXT),
        Print(" ".repeat(layout.total_width as usize)),
    )?;
    // ...
}
```

**After:**
```rust
pub fn render_title(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    active_label: &str,
) {
    // Fill background
    draw_rect(buffer, 0, 0, layout.total_width, 1, ' ', TITLE_TEXT, TITLE_BG);
    
    // Draw text
    let title = format!("▸ IDLE BLACKHOLE ◂  [{}]", active_label);
    draw_string(buffer, 2, 0, &title, TITLE_TEXT, TITLE_BG);
    // ...
}
```

### Phase 5: Optimization (1-2 hours)
**Optional enhancements:**

1. **Run-length encoding for horizontal runs:**
   - When multiple consecutive cells are identical, batch the writes
   - Reduces number of `MoveTo` calls

2. **Dirty region tracking:**
   - Track bounding boxes of changed regions
   - Skip diffing large unchanged areas

3. **Color optimization:**
   - Track last used colors to avoid redundant color changes
   - Already implemented in basic `render_diff`

4. **Skip unchanged rows:**
   - If entire row is unchanged, skip it entirely
   - Significant speedup for static content

## Implementation Requirements

### Dependencies
No new dependencies required. Uses existing:
- `crossterm` for terminal operations
- Standard library for data structures

### Performance Targets
- **Frame buffer allocation**: ~5KB for 120x40 terminal (negligible)
- **Diff calculation**: <1ms for typical terminal sizes
- **Rendering**: Only changed cells written to terminal
- **Expected improvement**: 90%+ reduction in terminal writes for typical frames

### Backward Compatibility
- All existing rendering code remains functional
- Gradual migration possible (convert one module at a time)
- Can test both approaches side-by-side

### Testing Strategy
1. **Unit tests** for Cell, FrameBuffer operations
2. **Integration tests** for BufferedRenderer diff logic
3. **Visual tests** in real terminals to verify no flickering
4. **Performance tests** to measure frame time improvements

### Error Handling
- Buffer operations are infallible (bounds checked)
- I/O errors propagate from `flush()` method
- Graceful handling of terminal resize events

## Migration Checklist

- [ ] Create `rendering` module structure
- [ ] Implement `Cell` structure with tests
- [ ] Implement `FrameBuffer` with tests
- [ ] Implement `BufferedRenderer` with diff logic
- [ ] Create drawing utility functions
- [ ] Add `BufferedRenderer` to `App` struct
- [ ] Update `App::render()` to use buffering
- [ ] Convert `ui::title` to buffer-based
- [ ] Convert `ui::sidebar` to buffer-based
- [ ] Convert `ui::status` to buffer-based
- [ ] Convert `ui::blackhole::black_hole` to buffer-based
- [ ] Convert `ui::research` to buffer-based
- [ ] Convert `render_quit_dialog` to buffer-based
- [ ] Remove all `Clear(ClearType::All)` calls
- [ ] Test in multiple terminal emulators
- [ ] Verify no flickering
- [ ] Profile performance improvements
- [ ] Document new rendering API

## Expected Outcomes

### Before (Current)
```
Frame Time: ~5-10ms per frame
Terminal Writes: ~5000 characters per frame (full screen)
Flickering: Visible in some terminals
```

### After (With Double Buffering)
```
Frame Time: ~1-3ms per frame
Terminal Writes: ~50-500 characters per frame (only changes)
Flickering: Eliminated
```

## Notes
- Initial implementation will be slightly slower than current for first frame
- Subsequent frames will be significantly faster
- Memory overhead is minimal (~10KB total)
- Code becomes more maintainable with clear separation of rendering logic
- Similar to `ratatui`'s approach, proven to work across all terminals

## References
- Ratatui double buffering: https://github.com/ratatui-org/ratatui/blob/main/src/buffer.rs
- Crossterm documentation: https://docs.rs/crossterm/latest/crossterm/
- Terminal rendering best practices: https://viewsourcecode.org/snaptoken/kilo/02.enteringRawMode.html
