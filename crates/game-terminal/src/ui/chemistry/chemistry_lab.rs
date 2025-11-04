use crossterm::style::Color;
use std::io;

use crate::data::chemistry::ChemistryRecipe;
use crate::data::element::ElementType;
use crate::data::CurrencyType;
use crate::input::ClickHandler;
use crate::layout::Layout;
use crate::rendering::{draw_string, FrameBuffer};
use crate::state::game_state::GameState;
use crate::theme::{CONTENT_BG, PLACEHOLDER_TEXT, SIDEBAR_TEXT, TITLE_ACCENT};
use crate::ui::chemistry::ChemistryView;

const CHEMISTRY_UNLOCK_RESEARCH: &str = "chemistry_lab";

pub fn render_chemistry_lab(
    buffer: &mut FrameBuffer,
    _click_handler: &mut ClickHandler,
    layout: &Layout,
    game_state: &GameState,
    view: &ChemistryView,
) -> io::Result<()> {
    // Check if chemistry lab is unlocked
    let is_unlocked = game_state.research_tree.is_unlocked(CHEMISTRY_UNLOCK_RESEARCH);

    if is_unlocked {
        render_unlocked_chemistry(buffer, layout, game_state, view)
    } else {
        render_locked_chemistry(buffer, layout)
    }
}

fn render_locked_chemistry(
    buffer: &mut FrameBuffer,
    layout: &Layout,
) -> io::Result<()> {
    // Calculate center position
    let content_center_x = layout.content_left + (layout.content_width / 2);
    let content_center_y = layout.content_top + ((layout.status_row - layout.content_top) / 2);

    let lock_y = content_center_y.saturating_sub(4);

    // Draw title
    let title = "CHEMISTRY LAB";
    let title_x = content_center_x.saturating_sub(title.len() as u16 / 2 - 1);
    let title_y = lock_y + 2;
    draw_string(
        buffer,
        title_x,
        title_y,
        title,
        TITLE_ACCENT,
        CONTENT_BG,
    );

    // Draw locked message
    let locked_msg = " LOCKED ";
    let msg_x = content_center_x.saturating_sub(locked_msg.len() as u16 / 2 - 3);
    let msg_y = title_y + 2;
    draw_string(
        buffer,
        msg_x,
        msg_y,
        locked_msg,
        Color::Rgb { r: 255, g: 100, b: 100 },
        CONTENT_BG,
    );

    // Draw requirement text
    let req_text = "Unlock in the Research Lab";
    let req_x = content_center_x.saturating_sub(req_text.len() as u16 / 2);
    let req_y = msg_y + 2;
    draw_string(
        buffer,
        req_x,
        req_y,
        req_text,
        PLACEHOLDER_TEXT,
        CONTENT_BG,
    );

    // Draw hint
    let hint = "Research the 'Chemistry Lab' node to access this feature";
    let hint_x = content_center_x.saturating_sub(hint.len() as u16 / 2);
    let hint_y = req_y + 1;
    draw_string(
        buffer,
        hint_x,
        hint_y,
        hint,
        Color::Rgb { r: 120, g: 140, b: 160 },
        CONTENT_BG,
    );

    Ok(())
}

fn render_unlocked_chemistry(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    game_state: &GameState,
    view: &ChemistryView,
) -> io::Result<()> {
    // Draw elements bar at top (left-aligned, like research lab but not centered)
    let bar_y = layout.content_top + 1;
    let bar_x = layout.content_left + 3; // Left-aligned with some padding
    
    let elements = ElementType::all();
    let mut current_x = bar_x;
    
    // Draw each element horizontally
    for element in elements.iter() {
        // Draw element symbol with color
        let symbol = element.symbol();
        draw_string(
            buffer,
            current_x,
            bar_y,
            symbol,
            element.color(),
            CONTENT_BG,
        );
        current_x += symbol.len() as u16;

        // Colon separator
        draw_string(
            buffer,
            current_x,
            bar_y,
            " ",
            Color::Rgb { r: 140, g: 160, b: 180 },
            CONTENT_BG,
        );
        current_x += 1;

        // Draw element amount
        let amount = element.get_amount(game_state);
        let amount_text = format!("{}", amount);
        draw_string(
            buffer,
            current_x,
            bar_y,
            &amount_text,
            Color::Rgb { r: 200, g: 255, b: 200 },
            CONTENT_BG,
        );
        current_x += amount_text.len() as u16;

        // Spacing between elements
        draw_string(
            buffer,
            current_x,
            bar_y,
            "   ",
            CONTENT_BG,
            CONTENT_BG,
        );
        current_x += 3;
    }

    // Render chemistry tree (horizontal layout from left to right)
    render_chemistry_tree(buffer, layout, game_state, view, bar_y + 3)?;

    Ok(())
}

/// Render the horizontal chemistry tree
fn render_chemistry_tree(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    game_state: &GameState,
    view: &ChemistryView,
    y: u16,
) -> io::Result<()> {
    let chemistry_tree = &game_state.chemistry_tree;
    
    // Node dimensions and spacing (wider than tall). Increased width, moderate height.
    let node_width = 40;
    let node_height = 11;
    let horizontal_spacing = 8;
    let vertical_spacing = 3;
    
    let start_x = layout.content_left + 3;
    let start_y = y;
    
    // First pass: Draw connection lines
    for (recipe_id, recipe) in &chemistry_tree.recipes {
        let is_unlocked = recipe.prerequisites_met(chemistry_tree);
        let node_x = start_x + (recipe.position.0 as u16) * (node_width + horizontal_spacing);
        let node_y = start_y + (recipe.position.1 as u16) * (node_height + vertical_spacing);
        let from_x = node_x + node_width;
        let from_y = node_y + (node_height / 2);
        
        // Draw lines to dependent recipes
        for other_recipe in chemistry_tree.recipes.values() {
            if other_recipe.prerequisites.contains(recipe_id) {
                let to_x = start_x + (other_recipe.position.0 as u16) * (node_width + horizontal_spacing);
                let to_y = start_y + (other_recipe.position.1 as u16) * (node_height + vertical_spacing);
                let to_connection_y = to_y + (node_height / 2);
                
                draw_connection_line(buffer, from_x, from_y, to_x, to_connection_y, is_unlocked)?;
            }
        }
    }
    
    // Second pass: Draw nodes (on top of lines)
    for (recipe_id, recipe) in &chemistry_tree.recipes {
        let node_x = start_x + (recipe.position.0 as u16) * (node_width + horizontal_spacing);
        let node_y = start_y + (recipe.position.1 as u16) * (node_height + vertical_spacing);
        
        let is_selected = view.selected_recipe_id.as_ref() == Some(recipe_id);
        
        render_chemistry_node(
            buffer,
            recipe,
            game_state,
            node_x,
            node_y,
            node_width,
            node_height,
            is_selected,
        )?;
    }
    
    Ok(())
}

/// Draw a connection line between two nodes (horizontal tree)
fn draw_connection_line(
    buffer: &mut FrameBuffer,
    from_x: u16,
    from_y: u16,
    to_x: u16,
    to_y: u16,
    unlocked: bool,
) -> io::Result<()> {
    let line_color = if unlocked {
        Color::Rgb { r: 80, g: 120, b: 100 }
    } else {
        Color::Rgb { r: 60, g: 60, b: 70 }
    };
    
    // Horizontal line from start to end
    if from_y == to_y {
        // Straight horizontal line
        for x in (from_x + 1)..to_x {
            draw_string(buffer, x, from_y, "─", line_color, CONTENT_BG);
        }
    } else {
        // Line with vertical component
        let mid_x = from_x + ((to_x - from_x) / 2);
        
        // Horizontal from start to middle
        for x in (from_x + 1)..mid_x {
            draw_string(buffer, x, from_y, "─", line_color, CONTENT_BG);
        }
        
        // Vertical from start_y to end_y at middle
        let (start_vert, end_vert) = if from_y < to_y {
            (from_y, to_y)
        } else {
            (to_y, from_y)
        };
        
        for y in start_vert..=end_vert {
            if y == from_y && from_y < to_y {
                draw_string(buffer, mid_x, y, "┐", line_color, CONTENT_BG);
            } else if y == to_y && from_y < to_y {
                draw_string(buffer, mid_x, y, "└", line_color, CONTENT_BG);
            } else if y == from_y && from_y > to_y {
                draw_string(buffer, mid_x, y, "┘", line_color, CONTENT_BG);
            } else if y == to_y && from_y > to_y {
                draw_string(buffer, mid_x, y, "┌", line_color, CONTENT_BG);
            } else {
                draw_string(buffer, mid_x, y, "│", line_color, CONTENT_BG);
            }
        }
        
        // Horizontal from middle to end
        for x in (mid_x + 1)..to_x {
            draw_string(buffer, x, to_y, "─", line_color, CONTENT_BG);
        }
    }
    
    Ok(())
}

/// Render a single chemistry node (tooltip-like appearance)
fn render_chemistry_node(
    buffer: &mut FrameBuffer,
    recipe: &ChemistryRecipe,
    game_state: &GameState,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    is_selected: bool,
) -> io::Result<()> {
    // Determine node colors based on state
    let can_afford = recipe.can_afford(game_state);
    let prereqs_met = recipe.prerequisites_met(&game_state.chemistry_tree);
    let is_crafting = game_state.active_recipe.as_ref() == Some(&recipe.id);
    
    let (mut bg_color, mut border_color) = if is_crafting {
        // Bright blue when crafting
        (
            Color::Rgb { r: 30, g: 50, b: 70 },
            Color::Rgb { r: 100, g: 150, b: 220 },
        )
    } else if !prereqs_met {
        // Gray when locked
        (
            Color::Rgb { r: 25, g: 30, b: 45 },
            Color::Rgb { r: 60, g: 70, b: 100 },
        )
    } else if can_afford {
        // Green when affordable
        (
            Color::Rgb { r: 30, g: 45, b: 40 },
            Color::Rgb { r: 80, g: 150, b: 100 },
        )
    } else {
        // Dim when can't afford
        (
            Color::Rgb { r: 35, g: 30, b: 40 },
            Color::Rgb { r: 100, g: 80, b: 100 },
        )
    };
    
    // Brighten border if selected
    if is_selected {
        border_color = Color::Rgb { r: 255, g: 220, b: 120 }; // Gold/yellow highlight
        // Also brighten background slightly
        if let Color::Rgb { r, g, b } = bg_color {
            bg_color = Color::Rgb { 
                r: r.saturating_add(10), 
                g: g.saturating_add(10), 
                b: b.saturating_add(10) 
            };
        }
    }

    // Draw border with research tree style
    draw_tooltip_border(buffer, x, y, width, height, border_color, bg_color)?;
    
    let title_color = Color::Rgb { r: 220, g: 230, b: 255 };
    let text_color = Color::Rgb { r: 180, g: 190, b: 220 };
    
    let mut current_y = y + 1;
    
    // Draw header (recipe name) - centered
    let max_header_len = (width - 4) as usize;
    let header_text = if recipe.name.chars().count() > max_header_len {
        let truncated: String = recipe.name.chars().take(max_header_len.saturating_sub(3)).collect();
        format!("{}...", truncated)
    } else {
        recipe.name.clone()
    };
    
    let header_padding_total = width.saturating_sub(header_text.len() as u16 + 2);
    let header_padding_left = header_padding_total / 2;
    let header_padding_right = header_padding_total - header_padding_left;
    
    let mut header_x = x + 1;
    draw_string(buffer, header_x, current_y, &" ".repeat(header_padding_left as usize), title_color, bg_color);
    header_x += header_padding_left;
    draw_string(buffer, header_x, current_y, &header_text, title_color, bg_color);
    header_x += header_text.len() as u16;
    draw_string(buffer, header_x, current_y, &" ".repeat(header_padding_right as usize), title_color, bg_color);
    current_y += 1;
    
    // Draw separator line after header
    draw_string(buffer, x + 1, current_y, &"─".repeat(width.saturating_sub(2) as usize), border_color, bg_color);
    current_y += 1;
    
    // Draw output (centered)
    let output_symbol = recipe.output.symbol();
    let output_text = format!("→ {} x{}", output_symbol, recipe.output_amount);
    let output_padding = width.saturating_sub(output_text.len() as u16 + 2);
    let output_x = x + 1 + (output_padding / 2);
    draw_string(buffer, output_x, current_y, &output_text, recipe.output.color(), bg_color);
    current_y += 2;
    
    // Draw progress bar if crafting, or craft time
    if is_crafting {
        let progress = (game_state.crafting_progress / recipe.craft_time).min(1.0);
        render_progress_bar(buffer, x + 2, current_y, width - 4, progress, bg_color)?;
        // Show time remaining on the next line
        let time_left = recipe.craft_time - game_state.crafting_progress;
        let time_text = format!("{:.1}s left", time_left.max(0.0));
        let time_x = x + (width / 2).saturating_sub(time_text.len() as u16 / 2);
        draw_string(buffer, time_x, current_y + 1, &time_text, Color::Rgb { r: 200, g: 220, b: 255 }, bg_color);
    } else {
        // Show craft time
        let time_text = format!("Time: {}s", recipe.craft_time as u32);
        let time_x = x + (width / 2).saturating_sub(time_text.len() as u16 / 2);
        draw_string(buffer, time_x, current_y, &time_text, Color::Rgb { r: 150, g: 160, b: 180 }, bg_color);
    }

    // Reserve a fixed area at the bottom for costs to avoid overflow.
    let cost_area_height: u16 = 3; // at least two extra lines for cost details
    let cost_start_y = y + height.saturating_sub(1 + cost_area_height); // position for separator above costs

    // Draw separator line before costs at the reserved start
    draw_string(buffer, x + 1, cost_start_y, &"─".repeat(width.saturating_sub(2) as usize), border_color, bg_color);

    // Collect costs
    let mut cost_lines = Vec::new();
    
    // Element costs
    if !recipe.element_costs.is_empty() {
        let elements_cost: Vec<String> = recipe.element_costs
            .iter()
            .map(|(elem, amt)| format!("{} {}", elem.symbol(), amt))
            .collect();
        cost_lines.push(elements_cost.join(" "));
    }
    
    // Energy and Matter costs
    let mut currency_costs = Vec::new();
    if recipe.energy_cost.mantissa > 0.0 {
        currency_costs.push(format!("◉ {}", recipe.energy_cost));
    }
    if recipe.matter_cost.mantissa > 0.0 {
        currency_costs.push(format!("◈ {}", recipe.matter_cost));
    }
    if !currency_costs.is_empty() {
        cost_lines.push(currency_costs.join(" "));
    }
    
    // Draw cost lines into the reserved bottom area (fixed height)
    let max_cost_len = (width - 4) as usize;
    for i in 0..cost_area_height {
        let line_text = cost_lines.get(i as usize).cloned().unwrap_or_else(|| String::new());
        let costs_display = if line_text.chars().count() > max_cost_len {
            let truncated: String = line_text.chars().take(max_cost_len.saturating_sub(3)).collect();
            format!("{}...", truncated)
        } else {
            line_text
        };

        let cost_x = x + 2;
        let draw_y = cost_start_y + 1 + i;
        draw_string(buffer, cost_x, draw_y, &costs_display, text_color, bg_color);
    }

    Ok(())
}

/// Draw a tooltip-style border (matching research tree style)
fn draw_tooltip_border(
    buffer: &mut FrameBuffer,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    border_color: Color,
    bg_color: Color,
) -> io::Result<()> {
    let mut current_y = y;
    
    // Top border with solid blocks
    let mut current_x = x;
    draw_string(buffer, current_x, current_y, "█", border_color, bg_color);
    current_x += 1;
    draw_string(
        buffer,
        current_x,
        current_y,
        &"▀".repeat(width.saturating_sub(2) as usize),
        border_color,
        bg_color,
    );
    current_x += width.saturating_sub(2);
    draw_string(buffer, current_x, current_y, "█", border_color, bg_color);
    current_y += 1;
    
    // Middle rows with side borders
    for _ in 1..(height - 1) {
        draw_string(buffer, x, current_y, "█", border_color, bg_color);
        draw_string(
            buffer,
            x + 1,
            current_y,
            &" ".repeat(width.saturating_sub(2) as usize),
            bg_color,
            bg_color,
        );
        draw_string(buffer, x + width - 1, current_y, "█", border_color, bg_color);
        current_y += 1;
    }
    
    // Bottom border with solid blocks
    current_x = x;
    draw_string(buffer, current_x, current_y, "█", border_color, bg_color);
    current_x += 1;
    draw_string(
        buffer,
        current_x,
        current_y,
        &"▄".repeat(width.saturating_sub(2) as usize),
        border_color,
        bg_color,
    );
    current_x += width.saturating_sub(2);
    draw_string(buffer, current_x, current_y, "█", border_color, bg_color);

    Ok(())
}

/// Render a progress bar
fn render_progress_bar(
    buffer: &mut FrameBuffer,
    x: u16,
    y: u16,
    width: u16,
    progress: f64,
    bg_color: Color,
) -> io::Result<()> {
    let filled = (progress * width as f64) as u16;
    let empty = width.saturating_sub(filled);

    draw_string(
        buffer,
        x,
        y,
        &"█".repeat(filled as usize),
        Color::Rgb { r: 100, g: 200, b: 100 },
        bg_color,
    );
    
    draw_string(
        buffer,
        x + filled,
        y,
        &"░".repeat(empty as usize),
        Color::Rgb { r: 60, g: 60, b: 60 },
        bg_color,
    );

    Ok(())
}
