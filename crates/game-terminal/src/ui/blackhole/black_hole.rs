use crossterm::style::Color;
use std::collections::HashSet;
use std::f32::consts::PI;
use std::io;

use crate::data::particle::PARTICLE_TIERS;
use crate::data::CurrencyType;
use crate::layout::Layout;
use crate::rendering::{draw_char, draw_rect, draw_string, FrameBuffer};
use crate::state::static_state::ENERGY_TO_MATTER_COST;
use crate::state::{big_number::BigNumber, game_state::GameState};
use crate::theme::{CONTENT_BG, PLACEHOLDER_TEXT, SIDEBAR_HIGHLIGHT_BG, TITLE_ACCENT};
use crate::typo::{LEFT_ROUND_BORDER, RIGHT_ROUND_BORDER};
use crate::ui::blackhole::particle::Particle;

pub fn render_black_hole(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    particles: &[Particle],
    tick: u64,
    game_state: &GameState,
) -> io::Result<()> {
    if layout.content_width == 0 || layout.content_height == 0 {
        return Ok(());
    }

    // Reserve space at top for UI elements
    let ui_height = 7u16; // Reserve 7 lines for UI
    let blackhole_top = layout.content_top + ui_height;

    // Render game stats UI at the top
    render_game_ui(buffer, layout, game_state)?;

    let center_x = layout.content_left as f32 + (layout.content_width as f32 / 2.0);
    let center_y = blackhole_top as f32 + ((layout.content_height - ui_height) as f32 / 2.0);
    let vertical_scale = 0.5; // Elliptical appearance for viewing angle
    let max_radius = (layout.content_width.min(layout.content_height) as f32 / 2.2).max(8.0);

    // Draw event horizon (the black hole itself)
    let event_horizon_radius = max_radius * 0.18;
    draw_circle(buffer, layout, center_x, center_y, event_horizon_radius, vertical_scale, '█', Color::Black,)?;

    // Draw photon sphere glow (gravitational lensing effect)
    let photon_sphere = max_radius * 0.22;
    draw_circle(buffer, layout, center_x, center_y, photon_sphere, vertical_scale, '▓', Color::Rgb{r: 40, g: 40, b: 60,},)?;

    // Draw inner accretion disk glow layers
    let inner_glow_colors = [
        (
            max_radius * 0.26,
            '▒',
            Color::Rgb {
                r: 80,
                g: 60,
                b: 100,
            },
        ),
        (
            max_radius * 0.30,
            '░',
            Color::Rgb {
                r: 120,
                g: 80,
                b: 140,
            },
        ),
    ];

    for (radius, glyph, color) in &inner_glow_colors {
        draw_circle(buffer, layout, center_x, center_y, *radius, vertical_scale, *glyph, *color,)?;
    }

    // Sort particles by radius for proper depth rendering (far to near)
    let mut sorted_particles: Vec<_> = particles.iter().collect();
    sorted_particles.sort_by(|a, b| b.radius.partial_cmp(&a.radius).unwrap());

    // Render particles with depth-based effects
    for particle in sorted_particles {
        let radius = particle.radius.min(max_radius);
        let angle = particle.angle;

        // Add slight oscillation for visual interest
        let oscillation = (tick as f32 * 0.02 + particle.phase).sin() * 0.3;
        let effective_radius = radius + oscillation;

        let x = center_x + effective_radius * angle.cos();
        let y = center_y + effective_radius * vertical_scale * angle.sin();
        let draw_x = x.round() as i32;
        let draw_y = y.round() as i32;

        if draw_x < layout.content_left as i32
            || draw_x >= layout.content_right() as i32
            || draw_y < layout.content_top as i32
            || draw_y >= layout.content_bottom() as i32
        {
            continue;
        }

        // Dim particles that are "behind" the black hole (near horizontal axis)
        let depth_factor = (angle.sin().abs() * 0.3 + 0.7).min(1.0);
        let use_dimmed = depth_factor < 0.85 && radius < max_radius * 0.6;

        let display_glyph = if use_dimmed {
            // Use dimmer version for depth
            match particle.glyph {
                '█' => '▓',
                '▓' => '▒',
                '▒' => '░',
                '●' => '◦',
                '◉' => '●',
                '✦' => '·',
                _ => particle.glyph,
            }
        } else {
            particle.glyph
        };

        draw_char(buffer, draw_x as u16, draw_y as u16, display_glyph, particle.color, CONTENT_BG,);
    }

    // Add some "Hawking radiation" sparkles near event horizon
    if tick % 3 == 0 {
        let radiation_radius = event_horizon_radius * 1.1;
        for i in 0..8 {
            let angle = (i as f32 / 8.0) * 2.0 * PI + (tick as f32 * 0.1);
            let x = center_x + radiation_radius * angle.cos();
            let y = center_y + radiation_radius * vertical_scale * angle.sin();
            let draw_x = x.round() as i32;
            let draw_y = y.round() as i32;

            if draw_x >= layout.content_left as i32
                && draw_x < layout.content_right() as i32
                && draw_y >= layout.content_top as i32
                && draw_y < layout.content_bottom() as i32
            {
                let sparkle_color = if tick % 6 < 3 {
                    Color::Rgb {
                        r: 150,
                        g: 180,
                        b: 255,
                    }
                } else {
                    Color::Rgb {
                        r: 200,
                        g: 200,
                        b: 255,
                    }
                };

                draw_char(buffer, draw_x as u16, draw_y as u16, '·', sparkle_color, CONTENT_BG,);
            }
        }
    }

    Ok(())
}

fn draw_circle(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    center_x: f32,
    center_y: f32,
    radius: f32,
    vertical_scale: f32,
    glyph: char,
    color: Color,
) -> io::Result<()> {
    if radius <= 0.5 {
        return Ok(());
    }

    // More steps for smoother circles
    let steps = ((radius * 16.0).max(48.0)) as usize;
    let mut visited = HashSet::with_capacity(steps);

    for step in 0..steps {
        let angle = (step as f32 / steps as f32) * 2.0 * PI;
        let x = center_x + radius * angle.cos();
        let y = center_y + radius * vertical_scale * angle.sin();
        let draw_x = x.round() as i32;
        let draw_y = y.round() as i32;

        if draw_x < layout.content_left as i32
            || draw_x >= layout.content_right() as i32
            || draw_y < layout.content_top as i32
            || draw_y >= layout.content_bottom() as i32
        {
            continue;
        }

        if visited.insert((draw_x, draw_y)) {
            draw_char(buffer, draw_x as u16, draw_y as u16, glyph, color, CONTENT_BG);
        }
    }

    Ok(())
}

pub fn render_placeholder(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    message: &str,
) -> io::Result<()> {
    if layout.content_width == 0 || layout.content_height == 0 {
        return Ok(());
    }

    let center_y = layout.content_top.saturating_add(layout.content_height / 2);

    // Draw decorative frame
    let frame_message = format!("[ {} ]", message);
    let x = layout.content_left.saturating_add(
        layout
            .content_width
            .saturating_sub(frame_message.len() as u16)
            / 2,
    );

    let decor_color = Color::Rgb {
        r: 80,
        g: 100,
        b: 140,
    };
    let text_color = Color::Rgb {
        r: 100,
        g: 120,
        b: 160,
    };

    // Top decoration
    if center_y > layout.content_top {
        let decor = "· · ·";
        let decor_x = layout
            .content_left
            .saturating_add(layout.content_width.saturating_sub(decor.len() as u16) / 2);
        draw_string(buffer, decor_x, center_y - 1, decor, decor_color, CONTENT_BG,);
    }

    // Main message
    draw_char(buffer, x, center_y, '[', text_color, CONTENT_BG);
    draw_string(
        buffer,
        x + 1,
        center_y,
        &format!(" {} ", message),
        text_color,
        CONTENT_BG,
    );
    draw_char(
        buffer,
        x + 3 + message.len() as u16,
        center_y,
        ']',
        text_color,
        CONTENT_BG,
    );

    // Bottom decoration
    if center_y.saturating_add(1) < layout.status_row {
        let decor = "· · ·";
        let decor_x = layout
            .content_left
            .saturating_add(layout.content_width.saturating_sub(decor.len() as u16) / 2);
        draw_string(
            buffer,
            decor_x,
            center_y + 1,
            decor,
            decor_color,
            CONTENT_BG,
        );
    }

    Ok(())
}

fn render_game_ui(
    buffer: &mut FrameBuffer,
    layout: &Layout,
    game_state: &GameState,
) -> io::Result<()> {
    if layout.content_width < 70 {
        return Ok(()); // Not enough space
    }

    let start_y = layout.content_top + 1;

    // Energy display - styled like the title bar and CENTERED
    let energy_value = format!("{}", game_state.energy);
    let energy_per_interval = game_state.get_energy_per_interval();
    let production_text = format!(
        "+{}/{}s",
        energy_per_interval as i64,
        game_state.get_feeding_interval() as i64
    );

    // Calculate total width for centering
    let energy_display = format!(" ◉ ENERGY ▸ {}  {}", energy_value, production_text);
    let energy_x = layout.content_left
        + (layout
            .content_width
            .saturating_sub(energy_display.len() as u16)
            / 2);

    // Draw energy display with multiple colored segments
    let mut current_x = energy_x;

    draw_string(buffer, current_x, start_y, " ◉ ", TITLE_ACCENT, CONTENT_BG);
    current_x += 3;

    draw_string(
        buffer,
        current_x,
        start_y,
        "ENERGY",
        Color::Rgb {
            r: 220,
            g: 230,
            b: 255,
        },
        CONTENT_BG,
    );
    current_x += 6;

    draw_string(
        buffer,
        current_x,
        start_y,
        " ▸ ",
        Color::Rgb {
            r: 150,
            g: 120,
            b: 200,
        },
        CONTENT_BG,
    );
    current_x += 3;

    draw_string(
        buffer,
        current_x,
        start_y,
        &energy_value,
        Color::Rgb {
            r: 255,
            g: 255,
            b: 255,
        },
        CONTENT_BG,
    );
    current_x += energy_value.len() as u16;

    draw_string(
        buffer,
        current_x,
        start_y,
        "  ",
        Color::Rgb {
            r: 80,
            g: 90,
            b: 120,
        },
        CONTENT_BG,
    );
    current_x += 2;

    draw_string(
        buffer,
        current_x,
        start_y,
        &production_text,
        Color::Rgb {
            r: 120,
            g: 220,
            b: 255,
        },
        CONTENT_BG,
    );

    // Matter display - below energy, also centered
    let matter_value = format!("{}", game_state.matter);
    let matter_display = format!(" ◈ MATTER ▸ {}", matter_value);
    let matter_x = layout.content_left
        + (layout
            .content_width
            .saturating_sub(matter_display.len() as u16)
            / 2);
    let matter_icon = format!("{}", CurrencyType::Matter.icon());

    // Draw matter display with multiple colored segments
    let mut current_x = matter_x;

    draw_string(
        buffer,
        current_x,
        start_y + 1,
        &matter_icon,
        CurrencyType::Matter.color(),
        CONTENT_BG,
    );
    current_x += matter_icon.len() as u16;

    draw_string(
        buffer,
        current_x,
        start_y + 1,
        "MATTER",
        Color::Rgb {
            r: 220,
            g: 200,
            b: 255,
        },
        CONTENT_BG,
    );
    current_x += 6;

    draw_string(
        buffer,
        current_x,
        start_y + 1,
        " ▸ ",
        Color::Rgb {
            r: 150,
            g: 120,
            b: 200,
        },
        CONTENT_BG,
    );
    current_x += 3;

    draw_string(
        buffer,
        current_x,
        start_y + 1,
        &matter_value,
        Color::Rgb {
            r: 240,
            g: 220,
            b: 255,
        },
        CONTENT_BG,
    );

    let button_start_y = start_y + 4; // +1 for energy, +1 for matter, +2 spacing

    // Calculate button width - each button has fixed width for alignment
    let button_width = 35; // Fixed width for consistent grid

    // Calculate total grid width for centering (2 columns with gap)
    let gap = 3;
    let total_grid_width = (button_width * 2) + gap;
    let grid_start_x =
        layout.content_left + (layout.content_width.saturating_sub(total_grid_width as u16) / 2);

    // Render 8 tiers in 4 rows × 2 columns grid
    for (tier_index, &tier) in PARTICLE_TIERS.iter().enumerate() {
        let owned = game_state.get_tier_particles(tier_index);
        let cost = tier.get_cost(owned);
        let requirement_met = tier.are_requirements_met(game_state);
        let unlocked = tier.is_unlocked(game_state);
        let can_afford = game_state.energy.can_afford(&cost) && requirement_met && unlocked;
        let t_energy = tier.energy_per_feed;

        // Calculate row and column
        let row = tier_index / 2;
        let col = tier_index % 2;

        let button_x = grid_start_x + (col as u16 * (button_width as u16 + gap as u16));
        let button_y = button_start_y + (row as u16 * 2);

        // Key number indicator
        let key_label = format!("{}", tier_index + 1);

        // Build button content with proper spacing
        let tier_label = format!("T{}", tier_index + 1);
        let cost_text = format!("{}", cost);
        let energy_text = format!("+{}", t_energy);
        let owned_text = format!("{}", owned);

        // Show requirement for tiers if not met
        let req_text = tier.get_requirement_text(game_state);
        // Show "LOCKED" if not unlocked
        let lock_text = tier.get_lock_text(game_state);

        if can_afford {
            // Affordable - styled like selected sidebar item with HIGH CONTRAST
            let mut current_x = button_x;

            draw_string(
                buffer,
                current_x,
                button_y,
                &key_label,
                TITLE_ACCENT,
                CONTENT_BG,
            );
            current_x += key_label.len() as u16;

            draw_string(buffer, current_x, button_y, " ", TITLE_ACCENT, CONTENT_BG);
            current_x += 1;

            draw_string(
                buffer,
                current_x,
                button_y,
                LEFT_ROUND_BORDER,
                SIDEBAR_HIGHLIGHT_BG,
                CONTENT_BG,
            );
            current_x += 1;

            draw_string(
                buffer,
                current_x,
                button_y,
                &format!("{} ", tier.glyph),
                tier.color,
                SIDEBAR_HIGHLIGHT_BG,
            );
            current_x += 2;

            draw_string(
                buffer,
                current_x,
                button_y,
                &format!("{:<4}", tier_label),
                Color::Rgb {
                    r: 255,
                    g: 250,
                    b: 220,
                },
                SIDEBAR_HIGHLIGHT_BG,
            );
            current_x += 4;

            draw_string(
                buffer,
                current_x,
                button_y,
                &format!(" {:>6}", cost_text),
                Color::Rgb {
                    r: 220,
                    g: 220,
                    b: 240,
                },
                SIDEBAR_HIGHLIGHT_BG,
            );
            current_x += 7;

            draw_string(
                buffer,
                current_x,
                button_y,
                &format!(" {:>7}", energy_text),
                tier.color,
                SIDEBAR_HIGHLIGHT_BG,
            );
            current_x += 8;

            draw_string(
                buffer,
                current_x,
                button_y,
                &format!(" {:>3}", owned_text),
                Color::Rgb {
                    r: 200,
                    g: 240,
                    b: 255,
                },
                SIDEBAR_HIGHLIGHT_BG,
            );
            current_x += 4;

            draw_string(
                buffer,
                current_x,
                button_y,
                RIGHT_ROUND_BORDER,
                SIDEBAR_HIGHLIGHT_BG,
                CONTENT_BG,
            );
        } else {
            // Not affordable - dimmed with better contrast
            let mut current_x = button_x;

            let placeholder = Color::Rgb {
                r: 100,
                g: 120,
                b: 150,
            };

            draw_string(
                buffer,
                current_x,
                button_y,
                &key_label,
                placeholder,
                CONTENT_BG,
            );
            current_x += key_label.len() as u16;

            draw_string(buffer, current_x, button_y, " ", placeholder, CONTENT_BG);
            current_x += 1;

            draw_string(
                buffer,
                current_x,
                button_y,
                &format!(" {} ", tier.glyph),
                Color::Rgb {
                    r: 60,
                    g: 70,
                    b: 100,
                },
                CONTENT_BG,
            );
            current_x += 3;

            draw_string(
                buffer,
                current_x,
                button_y,
                &format!("{:<4}", tier_label),
                Color::Rgb {
                    r: 140,
                    g: 160,
                    b: 200,
                },
                CONTENT_BG,
            );
            current_x += 4;

            if !lock_text.is_empty() {
                // Show "LOCKED" in red
                draw_string(
                    buffer,
                    current_x,
                    button_y,
                    &format!(" {:<12}", lock_text),
                    Color::Rgb {
                        r: 255,
                        g: 100,
                        b: 100,
                    },
                    CONTENT_BG,
                );
                current_x += 13;

                draw_string(buffer, current_x, button_y, " ", CONTENT_BG, CONTENT_BG);
            } else if !req_text.is_empty() {
                // Show requirement in red
                draw_string(
                    buffer,
                    current_x,
                    button_y,
                    &format!(" {:<12}", req_text),
                    Color::Rgb {
                        r: 255,
                        g: 100,
                        b: 100,
                    },
                    CONTENT_BG,
                );
                current_x += 13;

                draw_string(buffer, current_x, button_y, " ", CONTENT_BG, CONTENT_BG);
            } else {
                let placeholder = Color::Rgb {
                    r: 100,
                    g: 120,
                    b: 150,
                };

                draw_string(
                    buffer,
                    current_x,
                    button_y,
                    &format!(" {:>6}", cost_text),
                    placeholder,
                    CONTENT_BG,
                );
                current_x += 7;

                draw_string(
                    buffer,
                    current_x,
                    button_y,
                    &format!(" {:>7}", energy_text),
                    Color::Rgb {
                        r: 100,
                        g: 120,
                        b: 160,
                    },
                    CONTENT_BG,
                );
                current_x += 8;

                draw_string(
                    buffer,
                    current_x,
                    button_y,
                    &format!(" {:>3}", owned_text),
                    Color::Rgb {
                        r: 120,
                        g: 140,
                        b: 180,
                    },
                    CONTENT_BG,
                );
                current_x += 4;

                draw_string(buffer, current_x, button_y, " ", CONTENT_BG, CONTENT_BG);
            }
        }
    }

    // Black hole upgrade button - centered below particle buttons
    let upgrade_button_y = button_start_y + 9; // After 4 rows of particles + 1 space
    let bh_cost = game_state.get_blackhole_upgrade_cost();
    let can_upgrade = game_state.can_upgrade_blackhole();
    let bh_level = game_state.blackhole_level;
    let bh_mult = game_state.blackhole_multiplier;

    let upgrade_label = format!(
        "UPGRADE BLACK HOLE  Lv.{}  x{:.1}  Cost: {}",
        bh_level, bh_mult, bh_cost
    );
    let upgrade_x = layout.content_left
        + (layout
            .content_width
            .saturating_sub((upgrade_label.len() + 5) as u16)
            / 2);

    if can_upgrade {
        let mut current_x = upgrade_x;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            "B ",
            TITLE_ACCENT,
            CONTENT_BG,
        );
        current_x += 2;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            LEFT_ROUND_BORDER,
            SIDEBAR_HIGHLIGHT_BG,
            CONTENT_BG,
        );
        current_x += 1;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            "● ",
            Color::Rgb {
                r: 255,
                g: 200,
                b: 100,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += 2;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            "UPGRADE BLACK HOLE  ",
            Color::Rgb {
                r: 255,
                g: 250,
                b: 220,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += 20;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            &format!("Lv.{}  ", bh_level),
            Color::Rgb {
                r: 200,
                g: 240,
                b: 255,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += format!("Lv.{}  ", bh_level).len() as u16;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            &format!("x{:.1}  ", bh_mult),
            Color::Rgb {
                r: 150,
                g: 255,
                b: 150,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += format!("x{:.1}  ", bh_mult).len() as u16;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            &format!("Cost: {} ", bh_cost),
            Color::Rgb {
                r: 220,
                g: 220,
                b: 240,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += format!("Cost: {} ", bh_cost).len() as u16;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            RIGHT_ROUND_BORDER,
            SIDEBAR_HIGHLIGHT_BG,
            CONTENT_BG,
        );
    } else {
        let mut current_x = upgrade_x;

        let placeholder = Color::Rgb {
            r: 100,
            g: 120,
            b: 150,
        };

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            "B ",
            placeholder,
            CONTENT_BG,
        );
        current_x += 2;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            " ● ",
            Color::Rgb {
                r: 80,
                g: 90,
                b: 120,
            },
            CONTENT_BG,
        );
        current_x += 3;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            "UPGRADE BLACK HOLE  ",
            Color::Rgb {
                r: 140,
                g: 160,
                b: 200,
            },
            CONTENT_BG,
        );
        current_x += 20;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            &format!("Lv.{}  ", bh_level),
            Color::Rgb {
                r: 120,
                g: 140,
                b: 180,
            },
            CONTENT_BG,
        );
        current_x += format!("Lv.{}  ", bh_level).len() as u16;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            &format!("x{:.1}  ", bh_mult),
            Color::Rgb {
                r: 100,
                g: 130,
                b: 100,
            },
            CONTENT_BG,
        );
        current_x += format!("x{:.1}  ", bh_mult).len() as u16;

        draw_string(
            buffer,
            current_x,
            upgrade_button_y,
            &format!("Cost: {} ", bh_cost),
            placeholder,
            CONTENT_BG,
        );
    }

    // Matter collection button - centered below black hole upgrade button
    let matter_button_y = upgrade_button_y + 2;
    let matter_icon = '◈';
    let matter_gain = game_state.calculate_matter_gain();
    let matter_collection_unlocked = game_state.research_tree.is_unlocked("first_conversion");
    let can_collect_matter = game_state.can_collect_matter() && matter_collection_unlocked;

    // Calculate label width for centering
    let matter_label = format!(
        "COLLECT MATTER  {} +{} (Reset, keep {} {})",
        matter_icon, matter_gain, game_state.matter, matter_icon
    );
    let matter_x = layout.content_left
        + (layout
            .content_width
            .saturating_sub((matter_label.len() + 5) as u16)
            / 2);

    if can_collect_matter {
        let mut current_x = matter_x;

        draw_string(
            buffer,
            current_x,
            matter_button_y,
            "R ",
            TITLE_ACCENT,
            CONTENT_BG,
        );
        current_x += 2;

        draw_string(
            buffer,
            current_x,
            matter_button_y,
            LEFT_ROUND_BORDER,
            SIDEBAR_HIGHLIGHT_BG,
            CONTENT_BG,
        );
        current_x += 1;

        draw_string(
            buffer,
            current_x,
            matter_button_y,
            "● ",
            Color::Rgb {
                r: 255,
                g: 200,
                b: 100,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += 2;

        draw_string(
            buffer,
            current_x,
            matter_button_y,
            "COLLECT MATTER  ",
            Color::Rgb {
                r: 255,
                g: 250,
                b: 220,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += 16;

        draw_string(
            buffer,
            current_x,
            matter_button_y,
            &format!("{} ", matter_icon),
            Color::Rgb {
                r: 200,
                g: 160,
                b: 255,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += 2;

        draw_string(
            buffer,
            current_x,
            matter_button_y,
            &format!("+{} ", matter_gain),
            Color::Rgb {
                r: 150,
                g: 255,
                b: 150,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += format!("+{} ", matter_gain).len() as u16;

        draw_string(
            buffer,
            current_x,
            matter_button_y,
            &format!("(Reset, keep {} {})", game_state.matter, matter_icon),
            Color::Rgb {
                r: 180,
                g: 150,
                b: 200,
            },
            SIDEBAR_HIGHLIGHT_BG,
        );
        current_x += format!("(Reset, keep {} {})", game_state.matter, matter_icon).len() as u16;

        draw_string(
            buffer,
            current_x,
            matter_button_y,
            RIGHT_ROUND_BORDER,
            SIDEBAR_HIGHLIGHT_BG,
            CONTENT_BG,
        );
    } else if !matter_collection_unlocked {
        let mut current_x = matter_x;

        let placeholder = Color::Rgb {
            r: 100,
            g: 120,
            b: 150,
        };

        draw_string(buffer, current_x, matter_button_y, "R ", placeholder, CONTENT_BG);
        current_x += 2;

        draw_string(buffer, current_x, matter_button_y, " ● ", Color::Rgb {r: 80, g: 70, b: 100}, CONTENT_BG);
        current_x += 3;

        draw_string(buffer, current_x, matter_button_y, "COLLECT MATTER  ", Color::Rgb {r: 140, g: 130, b: 160}, CONTENT_BG);
        current_x += 16;

        draw_string(buffer, current_x, matter_button_y, "LOCKED (Research required) ", Color::Rgb {r: 255, g: 100, b: 100}, CONTENT_BG);
    } else {
        // Show requirement when not affordable
        let energy_needed = BigNumber::from_f64(ENERGY_TO_MATTER_COST);
        let energy_display = format!("Req: {} Energy", energy_needed);

        let mut current_x = matter_x;

        let placeholder = Color::Rgb {
            r: 100,
            g: 120,
            b: 150,
        };

        draw_string(buffer, current_x, matter_button_y, "R ", placeholder, CONTENT_BG);
        current_x += 2;

        draw_string(buffer, current_x, matter_button_y, " ● ", Color::Rgb {r: 80, g: 70, b: 100}, CONTENT_BG);
        current_x += 3;

        draw_string(buffer, current_x, matter_button_y, "COLLECT MATTER  ", Color::Rgb {r: 140, g: 130, b: 160}, CONTENT_BG);
        current_x += 16;

        draw_string(buffer, current_x, matter_button_y, &format!("{} ", energy_display), placeholder, CONTENT_BG,);
    }

    // Progress bar at the very bottom of the screen (static for now)
    let progress = 0.5; // Static value as requested
    let bar_width = layout.content_width.saturating_sub(6) as usize;
    let filled = (progress * bar_width as f64) as usize;
    let empty = bar_width.saturating_sub(filled);

    let bar_y = layout.status_row.saturating_sub(2);
    let bar_x = layout.content_left + 3;

    let mut current_x = bar_x;

    draw_string(buffer, current_x, bar_y, LEFT_ROUND_BORDER, SIDEBAR_HIGHLIGHT_BG, CONTENT_BG);
    current_x += 1;

    draw_string(buffer, current_x, bar_y, &"█".repeat(filled), SIDEBAR_HIGHLIGHT_BG, CONTENT_BG,);
    current_x += filled as u16;

    draw_string(buffer, current_x, bar_y, &"░".repeat(empty), Color::Rgb {r: 40, g: 50, b: 70}, CONTENT_BG);
    current_x += empty as u16;

    draw_string(buffer, current_x, bar_y, RIGHT_ROUND_BORDER, SIDEBAR_HIGHLIGHT_BG, CONTENT_BG);

    Ok(())
}
