/// Research tree rendering and navigation
use crossterm::style::Color;
use std::io;

use crate::data::currency::CurrencyType;
use crate::data::research::{ResearchNode, ResearchTree};
use crate::input::{ClickHandler, GameAction};
use crate::rendering::{draw_box_border, draw_char, draw_rect, draw_string, FrameBuffer};
use crate::state::game_state::GameState;
use crate::layout::Layout;
use crate::theme::CONTENT_BG;

/// Research tree view state for navigation
pub struct ResearchTreeView {
    /// Currently selected node ID
    pub selected_node_id: Option<String>,
    
    /// Camera offset for centering (in grid cells)
    pub camera_offset: (i32, i32), // (column_offset, row_offset)
}

impl ResearchTreeView {
    pub fn new() -> Self {
        Self {
            selected_node_id: None,
            camera_offset: (0, 0),
        }
    }
    
    /// Initialize view with the first root node selected
    pub fn initialize(&mut self, tree: &ResearchTree) {
        if !tree.roots.is_empty() {
            self.selected_node_id = Some(tree.roots[0].clone());
        }
    }
    
    /// Move selection in a direction (WASD)
    pub fn move_selection(&mut self, tree: &ResearchTree, direction: Direction) {
        if let Some(current_id) = &self.selected_node_id {
            if let Some(current_node) = tree.get_node(current_id) {
                let current_pos = current_node.position;
                
                // Find the closest node in the desired direction
                let target_pos = match direction {
                    Direction::Up => (current_pos.0, current_pos.1.saturating_sub(1)),
                    Direction::Down => (current_pos.0, current_pos.1 + 1),
                    Direction::Left => (current_pos.0.saturating_sub(1), current_pos.1),
                    Direction::Right => (current_pos.0 + 1, current_pos.1),
                };
                
                // Find node at target position
                for (id, node) in &tree.nodes {
                    if node.position == target_pos {
                        self.selected_node_id = Some(id.clone());
                        return;
                    }
                }
            }
        }
    }
    
    /// Get the screen position for a node (relative to content area)
    fn get_screen_position(&self, node: &ResearchNode, layout: &Layout) -> Option<(u16, u16)> {
        // Grid cell size
        let cell_width = 8;
        let cell_height = 5;
        
        // Calculate center of content area
        let center_x = layout.content_width / 2;
        let center_y = layout.content_height / 2;
        
        // Camera centering is handled by update_camera() method
        
        // Calculate screen position relative to camera
        let grid_x = node.position.0 as i32 - self.camera_offset.0;
        let grid_y = node.position.1 as i32 - self.camera_offset.1;
        
        let screen_x = center_x as i32 + (grid_x * cell_width);
        let screen_y = center_y as i32 + (grid_y * cell_height);
        
        // Check if on screen
        if screen_x >= 0 && screen_x < layout.content_width as i32
            && screen_y >= 0 && screen_y < layout.content_height as i32
        {
            Some((
                (layout.content_left as i32 + screen_x) as u16,
                (layout.content_top as i32 + screen_y) as u16,
            ))
        } else {
            None
        }
    }
    
    /// Update camera to center on selected node
    pub fn update_camera(&mut self, tree: &ResearchTree) {
        if let Some(selected_id) = &self.selected_node_id {
            if let Some(selected_node) = tree.get_node(selected_id) {
                self.camera_offset = (
                    selected_node.position.0 as i32,
                    selected_node.position.1 as i32,
                );
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// Render the research tree
pub fn render_research_tree(
    buffer: &mut FrameBuffer,
    click_handler: &mut ClickHandler,
    layout: &Layout,
    tree: &ResearchTree,
    view: &ResearchTreeView,
    game_state: &GameState,
) -> io::Result<()> {
    if layout.content_width < 30 || layout.content_height < 15 {
        return Ok(()); // Not enough space
    }
    
    // Draw currency bar at the top
    draw_currency_bar(buffer, layout, game_state)?;
    
    // Adjust layout to account for currency bar (1 line + 1 spacing)
    let tree_top = layout.content_top + 2;
    let tree_height = layout.content_height.saturating_sub(2);
    
    // Grid dimensions - wider spacing for better visuals
    let cell_width = 12;
    let cell_height = 6;
    
    let center_x = layout.content_left + layout.content_width / 2;
    let center_y = tree_top + tree_height / 2;
    
    // First pass: detect T-junctions where parent has multiple children branching
    let mut junctions: std::collections::HashSet<(u16, u16)> = std::collections::HashSet::new();
    
    for node in tree.nodes.values() {
        if node.children.len() > 1 {
            // Parent has multiple children - check if they create a T-junction
            if let Some((node_x, node_y)) = get_node_screen_pos(node, view, center_x, center_y, cell_width, cell_height) {
                let center_x1 = node_x + 4;
                let start_y = node_y + 4;
                
                // Group children by their row position to find those at the same level
                let mut children_by_row: std::collections::HashMap<u16, Vec<u16>> = std::collections::HashMap::new();
                
                for child_id in &node.children {
                    if let Some(child_node) = tree.get_node(child_id) {
                        if let Some((child_x, child_y)) = get_node_screen_pos(child_node, view, center_x, center_y, cell_width, cell_height) {
                            let center_x2 = child_x + 4;
                            
                            // Calculate mid_y for this connection
                            let mid_y = (start_y + child_y) / 2;
                            
                            children_by_row.entry(mid_y)
                                .or_insert_with(Vec::new)
                                .push(center_x2);
                        }
                    }
                }
                
                // For each row that has multiple children, create a T-junction at the parent's x position
                for (mid_y, child_x_positions) in children_by_row {
                    if child_x_positions.len() > 1 {
                        // Multiple children at the same level - this is a T-junction at parent position
                        junctions.insert((center_x1, mid_y));
                    }
                }
            }
        }
    }
    
    // Draw connections first (so they appear behind nodes)
    for node in tree.nodes.values() {
        if let Some((node_x, node_y)) = get_node_screen_pos(node, view, center_x, center_y, cell_width, cell_height) {
            // Draw lines to children
            for child_id in &node.children {
                if let Some(child_node) = tree.get_node(child_id) {
                    if let Some((child_x, child_y)) = get_node_screen_pos(child_node, view, center_x, center_y, cell_width, cell_height) {
                        draw_connection(buffer, layout, node_x, node_y, child_x, child_y, node.unlocked, &junctions)?;
                    }
                }
            }
        }
    }
    
    // Draw nodes
    for node in tree.nodes.values() {
        if let Some((node_x, node_y)) = get_node_screen_pos(node, view, center_x, center_y, cell_width, cell_height) {
            let is_selected = view.selected_node_id.as_ref() == Some(&node.id);
            draw_node(buffer, click_handler, layout, node, node_x, node_y, is_selected, view, game_state)?;
        }
    }
    
    // Draw tooltip for selected node
    if let Some(selected_id) = &view.selected_node_id {
        if let Some(selected_node) = tree.get_node(selected_id) {
            draw_tooltip(buffer, layout, selected_node, center_x, center_y, game_state)?;
        }
    }
    
    Ok(())
}

/// Get screen position for a node
fn get_node_screen_pos(
    node: &ResearchNode,
    view: &ResearchTreeView,
    center_x: u16,
    center_y: u16,
    cell_width: i32,
    cell_height: i32,
) -> Option<(u16, u16)> {
    let grid_x = node.position.0 as i32 - view.camera_offset.0;
    let grid_y = node.position.1 as i32 - view.camera_offset.1;
    
    let screen_x = center_x as i32 + (grid_x * cell_width);
    let screen_y = center_y as i32 + (grid_y * cell_height);
    
    if screen_x >= 0 && screen_y >= 0 {
        Some((screen_x as u16, screen_y as u16))
    } else {
        None
    }
}

/// Draw a connection line between two nodes with proper corners and junctions
fn draw_connection(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    x1: u16,
    y1: u16,
    x2: u16,
    y2: u16,
    unlocked: bool,
    junctions: &std::collections::HashSet<(u16, u16)>,
) -> io::Result<()> {
    let color = if unlocked {
        Color::Rgb { r: 120, g: 200, b: 255 } // Cyan-blue for unlocked
    } else {
        Color::Rgb { r: 70, g: 80, b: 120 } // Subtle dim for locked
    };
    
    // Calculate centers of nodes (node is 9 chars wide, center at 4)
    let center_x1 = x1 + 4;
    let center_x2 = x2 + 4;
    
    // Start from bottom of node1 (4 rows tall, so +4)
    let start_y = y1 + 4;
    let end_y = y2;
    
    // Check if nodes are in the same column (straight line case)
    if center_x1 == center_x2 {
        // Draw straight vertical line
        for y in start_y..end_y {
            if y >= layout.content_top && y < layout.content_top + layout.content_height
                && center_x1 >= layout.content_left && center_x1 < layout.content_left + layout.content_width
            {
                draw_char(buffer, center_x1, y, '│', color, CONTENT_BG);
            }
        }
        return Ok(());
    }
    
    // For connections that change columns, use the path routing
    let mid_y = (start_y + end_y) / 2;
    let going_right = center_x2 > center_x1;
    
    // Draw vertical line from node1 down to midpoint
    for y in start_y..mid_y {
        if y >= layout.content_top && y < layout.content_top + layout.content_height
            && center_x1 >= layout.content_left && center_x1 < layout.content_left + layout.content_width
        {
            draw_char(buffer, center_x1, y, '│', color, CONTENT_BG);
        }
    }
    
    // Draw corner or T-junction at the first junction (where vertical meets horizontal)
    if mid_y >= layout.content_top && mid_y < layout.content_top + layout.content_height
        && center_x1 >= layout.content_left && center_x1 < layout.content_left + layout.content_width
    {
        // Check if this is a T-junction point (parent with multiple children)
        let is_junction = junctions.contains(&(center_x1, mid_y));
        
        let corner_char = if is_junction {
            // This is a T-junction at parent position
            // Use ├ for branching right, ┤ for branching left
            if going_right {
                '├' // T-junction branching right
            } else {
                '┤' // T-junction branching left
            }
        } else {
            // Use rounded corner: ╰ for going right, ╯ for going left
            if going_right { '╰' } else { '╯' }
        };
        
        draw_char(buffer, center_x1, mid_y, corner_char, color, CONTENT_BG);
    }
    
    // Draw horizontal line
    let start_x = center_x1.min(center_x2);
    let end_x = center_x1.max(center_x2);
    for x in (start_x + 1)..end_x {
        if mid_y >= layout.content_top && mid_y < layout.content_top + layout.content_height
            && x >= layout.content_left && x < layout.content_left + layout.content_width
        {
            draw_char(buffer, x, mid_y, '─', color, CONTENT_BG);
        }
    }
    
    // Draw corner at the second junction (where horizontal meets vertical going down)
    if mid_y >= layout.content_top && mid_y < layout.content_top + layout.content_height
        && center_x2 >= layout.content_left && center_x2 < layout.content_left + layout.content_width
    {
        // Use rounded corner: ╮ for coming from left, ╭ for coming from right
        let corner_char = if going_right { '╮' } else { '╭' };
        
        draw_char(buffer, center_x2, mid_y, corner_char, color, CONTENT_BG);
    }
    
    // Draw vertical line from midpoint to node2
    for y in (mid_y + 1)..end_y {
        if y >= layout.content_top && y < layout.content_top + layout.content_height
            && center_x2 >= layout.content_left && center_x2 < layout.content_left + layout.content_width
        {
            draw_char(buffer, center_x2, y, '│', color, CONTENT_BG);
        }
    }
    
    Ok(())
}

/// Draw a research node
fn draw_node(
    buffer: &mut FrameBuffer,
    click_handler: &mut ClickHandler,
    layout: &Layout,
    node: &ResearchNode,
    x: u16,
    y: u16,
    is_selected: bool,
    view: &ResearchTreeView,
    game_state: &GameState,
) -> io::Result<()> {
    // Check bounds
    if x < layout.content_left || x >= layout.content_left + layout.content_width
        || y < layout.content_top || y >= layout.content_top + layout.content_height
    {
        return Ok(());
    }
    
    // Register click region for this node
    // Node is 9 chars wide × 4 rows tall
    let node_width = 9u16;
    let node_height = 4u16;
    
    // Determine action based on whether node is already selected
    let action = if is_selected {
        // If clicking on already selected node, try to unlock it
        GameAction::UnlockResearch(node.id.clone())
    } else {
        // If clicking on unselected node, just select it
        GameAction::SelectResearchNode(node.id.clone())
    };
    
    click_handler.register_click(x, y, node_width, node_height, action);
    
    let can_afford = match node.currency {
        CurrencyType::Energy => game_state.energy.can_afford(&node.cost),
        CurrencyType::Matter => game_state.matter.can_afford(&node.cost),
    };
    
    let can_unlock = !node.unlocked && can_afford;
    
    // Determine colors based on state - matching sidebar theme
    let (bg_color, border_color) = if node.unlocked {
        // Unlocked - bright green theme
        (
            Color::Rgb { r: 35, g: 70, b: 55 },
            Color::Rgb { r: 100, g: 220, b: 140 },
        )
    } else if is_selected && can_unlock {
        // Selected and can afford - gold/purple theme
        (
            Color::Rgb { r: 60, g: 50, b: 90 },
            Color::Rgb { r: 180, g: 140, b: 220 },
        )
    } else if is_selected {
        // Selected but can't afford - muted purple
        (
            Color::Rgb { r: 50, g: 45, b: 75 },
            Color::Rgb { r: 120, g: 100, b: 160 },
        )
    } else if can_unlock {
        // Not selected but can afford - available blue
        (
            Color::Rgb { r: 40, g: 45, b: 70 },
            Color::Rgb { r: 100, g: 120, b: 180 },
        )
    } else {
        // Locked and can't afford - very dim
        (
            Color::Rgb { r: 25, g: 30, b: 45 },
            Color::Rgb { r: 60, g: 70, b: 100 },
        )
    };
    
    // Get icon pattern from node
    let icon_pattern = &node.icon;
    
    // Draw larger node box with rounded corners
    // Node is 9 chars wide × 4 rows tall
    let node_display = vec![
        "▄▀▀▀▀▀▀▀▄",
        "█       █",
        "█       █",
        "▀▄▄▄▄▄▄▄▀",
    ];
    
    for (i, line) in node_display.iter().enumerate() {
        let draw_y = y + i as u16;
        if draw_y >= layout.content_top && draw_y < layout.content_top + layout.content_height {
            for (j, ch) in line.chars().enumerate() {
                let draw_x = x + j as u16;
                if draw_x >= layout.content_left && draw_x < layout.content_left + layout.content_width {
                    // Inner area (rows 1-2, cols 1-7) - render icon pattern
                    if (i == 1 || i == 2) && j >= 2 && j <= 6 {
                        let icon_row = (i - 1) as usize;
                        let icon_col = (j - 2) as usize;
                        
                        if let Some(icon_color) = icon_pattern[icon_row][icon_col] {
                            // Draw colored pixel
                            draw_char(buffer, draw_x, draw_y, ' ', icon_color, icon_color);
                        } else {
                            // Draw background
                            draw_char(buffer, draw_x, draw_y, ' ', bg_color, bg_color);
                        }
                    }
                    // Background fill (other inner areas)
                    else if i > 0 && i < 3 && j > 0 && j < 8 {
                        draw_char(buffer, draw_x, draw_y, ' ', bg_color, bg_color);
                    }
                    // Border (needs bg_color for top/bottom to make icon pattern work)
                    else {
                        let border_bg = if i == 0 || i == 3 { bg_color } else { CONTENT_BG };
                        draw_char(buffer, draw_x, draw_y, ch, border_color, border_bg);
                    }
                }
            }
        }
    }
    
    Ok(())
}

/// Draw tooltip above selected node
fn draw_tooltip(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    node: &ResearchNode,
    center_x: u16,
    center_y: u16,
    game_state: &GameState,
) -> io::Result<()> {
    // Tooltip dimensions
    let tooltip_width = 50.min(layout.content_width.saturating_sub(6));
    let max_content_width = tooltip_width.saturating_sub(4) as usize;
    
    // Wrap description text
    let wrapped_lines = wrap_text(&node.description, max_content_width);
    let tooltip_height = 5 + wrapped_lines.len() as u16; // title + separator + lines + separator + cost
    
    // Position tooltip above center
    let tooltip_x = center_x.saturating_sub(tooltip_width / 2);
    let tooltip_y = center_y.saturating_sub(tooltip_height + 3);
    
    if tooltip_y < layout.content_top {
        return Ok(()); // Not enough space
    }
    
    let currency_icon = node.currency.icon();
    let currency_color = node.currency.color();
    
    let can_afford = match node.currency {
        CurrencyType::Energy => game_state.energy.can_afford(&node.cost),
        CurrencyType::Matter => game_state.matter.can_afford(&node.cost),
    };
    
    // Background colors matching sidebar theme
    let bg_medium = Color::Rgb { r: 30, g: 35, b: 55 };
    let border_color = Color::Rgb { r: 60, g: 70, b: 100 };
    let title_color = Color::Rgb { r: 220, g: 230, b: 255 };
    let text_color = Color::Rgb { r: 180, g: 190, b: 220 };
    
    let mut current_y = tooltip_y;
    
    // Top border with decorative corners
    let mut current_x = tooltip_x;
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_x += 1;
    draw_string(
        buffer,
        current_x,
        current_y,
        &"▀".repeat(tooltip_width.saturating_sub(2) as usize),
        border_color,
        bg_medium,
    );
    current_x += tooltip_width.saturating_sub(2);
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_y += 1;
    
    // Title row: name (centered)
    let title_padding_total = tooltip_width.saturating_sub(node.name.len() as u16 + 2);
    let title_padding_left = title_padding_total / 2;
    let title_padding_right = title_padding_total - title_padding_left;
    
    current_x = tooltip_x;
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_x += 1;
    draw_string(
        buffer,
        current_x,
        current_y,
        &" ".repeat(title_padding_left as usize),
        title_color,
        bg_medium,
    );
    current_x += title_padding_left;
    draw_string(buffer, current_x, current_y, &node.name, title_color, bg_medium);
    current_x += node.name.len() as u16;
    draw_string(
        buffer,
        current_x,
        current_y,
        &" ".repeat(title_padding_right as usize),
        title_color,
        bg_medium,
    );
    current_x += title_padding_right;
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_y += 1;
    
    // Separator
    current_x = tooltip_x;
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_x += 1;
    draw_string(
        buffer,
        current_x,
        current_y,
        &"─".repeat(tooltip_width.saturating_sub(2) as usize),
        border_color,
        bg_medium,
    );
    current_x += tooltip_width.saturating_sub(2);
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_y += 1;
    
    // Description lines
    for line in wrapped_lines {
        let line_padding = tooltip_width.saturating_sub(line.len() as u16 + 4);
        current_x = tooltip_x;
        draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
        current_x += 1;
        draw_string(
            buffer,
            current_x,
            current_y,
            &format!(" {} ", line),
            text_color,
            bg_medium,
        );
        current_x += line.len() as u16 + 2;
        draw_string(
            buffer,
            current_x,
            current_y,
            &" ".repeat(line_padding as usize),
            text_color,
            bg_medium,
        );
        current_x += line_padding;
        draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
        current_y += 1;
    }
    
    // Separator before cost
    current_x = tooltip_x;
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_x += 1;
    draw_string(
        buffer,
        current_x,
        current_y,
        &"─".repeat(tooltip_width.saturating_sub(2) as usize),
        border_color,
        bg_medium,
    );
    current_x += tooltip_width.saturating_sub(2);
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_y += 1;
    
    // Cost/Status row
    let status_text = if node.unlocked {
        " Unlocked".to_string()
    } else if can_afford {
        format!("Cost: {} {}  [Space] Buy", node.cost, currency_icon)
    } else {
        format!("Cost: {} {}", node.cost, currency_icon)
    };
    
    let status_color = if node.unlocked {
        Color::Rgb { r: 120, g: 255, b: 180 }
    } else if can_afford {
        currency_color
    } else {
        Color::Rgb { r: 255, g: 120, b: 120 }
    };
    
    let status_padding_total = tooltip_width.saturating_sub(status_text.len() as u16);
    let status_padding_left = status_padding_total / 2;
    let status_padding_right = status_padding_total - status_padding_left;
    
    current_x = tooltip_x;
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_x += 1;
    draw_string(
        buffer,
        current_x,
        current_y,
        &" ".repeat(status_padding_left as usize),
        border_color,
        bg_medium,
    );
    current_x += status_padding_left;
    draw_string(buffer, current_x, current_y, &status_text, status_color, bg_medium);
    current_x += status_text.len() as u16 - 2;
    draw_string(
        buffer,
        current_x,
        current_y,
        &" ".repeat(status_padding_right as usize),
        border_color,
        bg_medium,
    );
    current_x += status_padding_right;
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_y += 1;
    
    // Bottom border
    current_x = tooltip_x;
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    current_x += 1;
    draw_string(
        buffer,
        current_x,
        current_y,
        &"▄".repeat(tooltip_width.saturating_sub(2) as usize),
        border_color,
        bg_medium,
    );
    current_x += tooltip_width.saturating_sub(2);
    draw_char(buffer, current_x, current_y, '█', border_color, bg_medium);
    
    Ok(())
}

/// Wrap text to fit within a maximum width
fn wrap_text(text: &str, max_width: usize) -> Vec<String> {
    if max_width == 0 {
        return vec![text.to_string()];
    }
    
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut lines = Vec::new();
    let mut current_line = String::new();
    
    for word in words {
        // If adding this word would exceed max_width
        if current_line.len() + word.len() + 1 > max_width {
            if !current_line.is_empty() {
                lines.push(current_line.trim().to_string());
                current_line = String::new();
            }
            
            // If single word is longer than max_width, split it
            if word.len() > max_width {
                let mut remaining = word;
                while remaining.len() > max_width {
                    lines.push(remaining[..max_width].to_string());
                    remaining = &remaining[max_width..];
                }
                if !remaining.is_empty() {
                    current_line = remaining.to_string();
                }
            } else {
                current_line = word.to_string();
            }
        } else {
            if !current_line.is_empty() {
                current_line.push(' ');
            }
            current_line.push_str(word);
        }
    }
    
    if !current_line.is_empty() {
        lines.push(current_line.trim().to_string());
    }
    
    if lines.is_empty() {
        lines.push(String::new());
    }
    
    lines
}

/// Draw compact currency bar at the top of the research screen
fn draw_currency_bar(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    game_state: &GameState,
) -> io::Result<()> {
    let bar_y = layout.content_top + 1;
    
    // Get currency values
    let energy_value = format!("{}", game_state.energy);
    let matter_value = format!("{}", game_state.matter);
    
    // Build display string
    let display = format!(" {} ENERGY ▸ {}    {} MATTER ▸ {}", 
        CurrencyType::Energy.icon(),
        energy_value,
        CurrencyType::Matter.icon(),
        matter_value
    );
    
    // Center the display
    let bar_x = layout.content_left + (layout.content_width.saturating_sub(display.len() as u16) / 2);
    
    let mut current_x = bar_x;
    
    // Energy icon
    draw_string(
        buffer,
        current_x,
        bar_y,
        &format!(" {} ", CurrencyType::Energy.icon()),
        CurrencyType::Energy.color(),
        CONTENT_BG,
    );
    current_x += 3;
    
    // ENERGY label
    draw_string(
        buffer,
        current_x,
        bar_y,
        "ENERGY",
        Color::Rgb { r: 220, g: 230, b: 255 },
        CONTENT_BG,
    );
    current_x += 6;
    
    // Arrow
    draw_string(
        buffer,
        current_x,
        bar_y,
        " ▸ ",
        Color::Rgb { r: 150, g: 120, b: 200 },
        CONTENT_BG,
    );
    current_x += 3;
    
    // Energy value
    draw_string(
        buffer,
        current_x,
        bar_y,
        &energy_value,
        Color::Rgb { r: 255, g: 255, b: 255 },
        CONTENT_BG,
    );
    current_x += energy_value.len() as u16;
    
    // Spacing
    draw_string(
        buffer,
        current_x,
        bar_y,
        "    ",
        Color::Rgb { r: 80, g: 90, b: 120 },
        CONTENT_BG,
    );
    current_x += 4;
    
    // Matter icon
    draw_string(
        buffer,
        current_x,
        bar_y,
        &format!("{} ", CurrencyType::Matter.icon()),
        CurrencyType::Matter.color(),
        CONTENT_BG,
    );
    current_x += 2;
    
    // MATTER label
    draw_string(
        buffer,
        current_x,
        bar_y,
        "MATTER",
        Color::Rgb { r: 220, g: 200, b: 255 },
        CONTENT_BG,
    );
    current_x += 6;
    
    // Arrow
    draw_string(
        buffer,
        current_x,
        bar_y,
        " ▸ ",
        Color::Rgb { r: 150, g: 120, b: 200 },
        CONTENT_BG,
    );
    current_x += 3;
    
    // Matter value
    draw_string(
        buffer,
        current_x,
        bar_y,
        &matter_value,
        Color::Rgb { r: 255, g: 255, b: 255 },
        CONTENT_BG,
    );
    
    Ok(())
}
