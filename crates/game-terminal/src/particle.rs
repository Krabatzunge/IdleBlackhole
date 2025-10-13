use crossterm::style::Color;
use rand::{rngs::StdRng, seq::SliceRandom, Rng};
use std::f32::consts::PI;

use crate::theme::{
    HOT_CORE_COLORS, INNER_DISK_CHARS, MID_DISK_CHARS, MID_DISK_COLORS, OUTER_DISK_CHARS,
    OUTER_DISK_COLORS, WARM_INNER_COLORS,
};

pub struct Particle {
    pub angle: f32,
    pub radius: f32,
    pub angular_velocity: f32,
    pub glyph: char,
    pub color: Color,
    pub brightness: f32, // 0.0 to 1.0 for pulsing effect
    pub phase: f32,      // For animation offset
    pub tier: usize,     // 0-3 for tier 1-4
}

impl Particle {
    pub fn random(rng: &mut StdRng, min_radius: f32, max_radius: f32) -> Self {
        Self::random_with_tier(rng, min_radius, max_radius, 0)
    }
    
    pub fn random_with_tier(rng: &mut StdRng, min_radius: f32, max_radius: f32, tier: usize) -> Self {
        let radius = if max_radius <= min_radius {
            min_radius
        } else {
            rng.gen_range(min_radius..max_radius)
        };
        let angle = rng.gen_range(0.0..(2.0 * PI));

        // Particles closer to black hole orbit faster (Kepler's third law approximation)
        let base_velocity = 0.02;
        let radius_factor = (max_radius / radius.max(1.0)).sqrt();
        let angular_velocity = base_velocity * radius_factor * rng.gen_range(0.8..1.2);

        // Choose appearance based on tier
        let (glyph, color) = Self::appearance_for_tier(rng, tier);

        let brightness = rng.gen_range(0.7..1.0);
        let phase = rng.gen_range(0.0..(2.0 * PI));

        Self {
            angle,
            radius,
            angular_velocity,
            glyph,
            color,
            brightness,
            phase,
            tier,
        }
    }
    
    fn appearance_for_tier(rng: &mut StdRng, tier: usize) -> (char, Color) {
        match tier {
            0 => {
                // Tier 1: Blue/Cyan particles
                let glyphs = ['·', '˙', '∘', '○'];
                let colors = [
                    Color::Rgb { r: 100, g: 150, b: 255 },
                    Color::Rgb { r: 120, g: 180, b: 255 },
                    Color::Rgb { r: 80, g: 140, b: 230 },
                ];
                (*glyphs.choose(rng).unwrap(), *colors.choose(rng).unwrap())
            }
            1 => {
                // Tier 2: Purple/Magenta particles
                let glyphs = ['*', '✦', '◆', '◈'];
                let colors = [
                    Color::Rgb { r: 200, g: 100, b: 255 },
                    Color::Rgb { r: 220, g: 120, b: 255 },
                    Color::Rgb { r: 180, g: 80, b: 230 },
                ];
                (*glyphs.choose(rng).unwrap(), *colors.choose(rng).unwrap())
            }
            2 => {
                // Tier 3: Red/Orange particles
                let glyphs = ['●', '◉', '◎', '⬤'];
                let colors = [
                    Color::Rgb { r: 255, g: 100, b: 100 },
                    Color::Rgb { r: 255, g: 140, b: 80 },
                    Color::Rgb { r: 255, g: 120, b: 60 },
                ];
                (*glyphs.choose(rng).unwrap(), *colors.choose(rng).unwrap())
            }
            3 => {
                // Tier 4: Gold/Yellow particles
                let glyphs = ['★', '✦', '◆', '◈'];
                let colors = [
                    Color::Rgb { r: 255, g: 215, b: 0 },
                    Color::Rgb { r: 255, g: 230, b: 100 },
                    Color::Rgb { r: 255, g: 200, b: 50 },
                ];
                (*glyphs.choose(rng).unwrap(), *colors.choose(rng).unwrap())
            }
            4 => {
                // Tier 5: Cyan/Teal particles
                let glyphs = ['◆', '◈', '⬥', '⬦'];
                let colors = [
                    Color::Rgb { r: 0, g: 255, b: 200 },
                    Color::Rgb { r: 50, g: 255, b: 220 },
                    Color::Rgb { r: 20, g: 240, b: 200 },
                ];
                (*glyphs.choose(rng).unwrap(), *colors.choose(rng).unwrap())
            }
            5 => {
                // Tier 6: Bright Pink particles
                let glyphs = ['✧', '✦', '★', '☆'];
                let colors = [
                    Color::Rgb { r: 255, g: 50, b: 200 },
                    Color::Rgb { r: 255, g: 80, b: 220 },
                    Color::Rgb { r: 255, g: 60, b: 210 },
                ];
                (*glyphs.choose(rng).unwrap(), *colors.choose(rng).unwrap())
            }
            6 => {
                // Tier 7: Lime/Green particles
                let glyphs = ['◉', '◎', '⦿', '●'];
                let colors = [
                    Color::Rgb { r: 150, g: 255, b: 50 },
                    Color::Rgb { r: 170, g: 255, b: 80 },
                    Color::Rgb { r: 130, g: 255, b: 30 },
                ];
                (*glyphs.choose(rng).unwrap(), *colors.choose(rng).unwrap())
            }
            7 => {
                // Tier 8: White/Prismatic particles (ultimate!)
                let glyphs = ['✦', '★', '◆', '◈'];
                let colors = [
                    Color::Rgb { r: 255, g: 255, b: 255 },
                    Color::Rgb { r: 240, g: 250, b: 255 },
                    Color::Rgb { r: 255, g: 245, b: 250 },
                ];
                (*glyphs.choose(rng).unwrap(), *colors.choose(rng).unwrap())
            }
            _ => ('·', Color::White),
        }
    }

    fn appearance_for_radius(rng: &mut StdRng, ratio: f32) -> (char, Color) {
        // ratio: 0.0 = inner disk (hot), 1.0 = outer disk (cool)
        if ratio < 0.25 {
            // Hot inner disk - bright, dense particles
            let glyph = *INNER_DISK_CHARS.choose(rng).unwrap_or(&'●');
            let color = *HOT_CORE_COLORS.choose(rng).unwrap_or(&Color::White);
            (glyph, color)
        } else if ratio < 0.5 {
            // Warm transition zone
            let glyph = *INNER_DISK_CHARS.choose(rng).unwrap_or(&'*');
            let color = *WARM_INNER_COLORS.choose(rng).unwrap_or(&Color::Yellow);
            (glyph, color)
        } else if ratio < 0.75 {
            // Mid disk
            let glyph = *MID_DISK_CHARS.choose(rng).unwrap_or(&'*');
            let color = *MID_DISK_COLORS.choose(rng).unwrap_or(&Color::Magenta);
            (glyph, color)
        } else {
            // Outer disk - cooler, sparse particles
            let glyph = *OUTER_DISK_CHARS.choose(rng).unwrap_or(&'·');
            let color = *OUTER_DISK_COLORS.choose(rng).unwrap_or(&Color::Cyan);
            (glyph, color)
        }
    }

    pub fn update_appearance(&mut self, rng: &mut StdRng, min_radius: f32, max_radius: f32) {
        let radius_ratio = (self.radius - min_radius) / (max_radius - min_radius).max(1.0);
        let (new_glyph, new_color) = Self::appearance_for_radius(rng, radius_ratio);
        self.glyph = new_glyph;
        self.color = new_color;
    }
}
