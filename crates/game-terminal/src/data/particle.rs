use crossterm::style::Color;

use crate::{
    data::{self, research},
    state::{
        big_number::BigNumber,
        game_state::{self, GameState},
    },
};

#[derive(Clone, Copy, Debug)]
pub struct ParticleRequirement {
    pub tier: usize,
    pub amount: BigNumber,
}

pub trait ParticleLock: std::fmt::Debug {
    fn is_locked(&self, game_state: &GameState) -> bool;
}

#[derive(Clone, Copy, Debug)]
pub struct TierLock {
    pub tier: usize,
}

impl ParticleLock for TierLock {
    fn is_locked(&self, game_state: &GameState) -> bool {
        // Implementation depends on your game state
        todo!()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ResearchLock {
    pub research: &'static str,
}

impl ParticleLock for ResearchLock {
    fn is_locked(&self, game_state: &GameState) -> bool {
        !game_state.research_tree.is_unlocked(self.research)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AllLock;

impl ParticleLock for AllLock {
    fn is_locked(&self, game_state: &GameState) -> bool {
        true
    }
}
/// Particle tier definition
#[derive(Clone, Copy, Debug)]
pub struct ParticleTier {
    pub glyph: &'static str,
    pub color: Color,
    pub base_cost: f64,
    pub energy_per_feed: f64,
    pub cost_multiplier: f64,
    pub particle_locks: &'static [&'static dyn ParticleLock],
    pub requirements: &'static [ParticleRequirement],
}

impl ParticleTier {
    pub fn get_cost(&self, owned: BigNumber) -> BigNumber {
        if owned.mantissa == 0.0 {
            return BigNumber::from_f64(self.base_cost);
        }

        let owned_value = owned.mantissa * 10_f64.powi(owned.exponent);
        let cost_multiplier = self.cost_multiplier.powf(owned_value.min(1000.0));

        let raw_cost = self.base_cost * cost_multiplier;

        // Always ceil to whole number to avoid fractional costs
        BigNumber::from_f64(raw_cost.ceil())
    }

    pub fn are_requirements_met(&self, game_state: &GameState) -> bool {
        for req in self.requirements {
            let owned = game_state.get_tier_particles(req.tier);
            if owned.exponent < req.amount.exponent {
                return false;
            }
            if owned.mantissa < req.amount.mantissa && owned.exponent == req.amount.exponent {
                return false;
            }
        }
        true
    }

    pub fn get_requirement_text(&self, game_state: &GameState) -> String {
        for req in self.requirements {
            let owned = game_state.get_tier_particles(req.tier);
            if (owned.mantissa < req.amount.mantissa && owned.exponent == req.amount.exponent) || owned.exponent < req.amount.exponent {
                return format!("Req: {} T{}", req.amount.subtract(&owned), req.tier + 1);
            }
        }
        String::new()
    }

    pub fn is_unlocked(&self, game_state: &GameState) -> bool {
        for lock in self.particle_locks {
            if lock.is_locked(game_state) {
                return false;
            }
        }
        true
    }

    pub fn get_lock_text(&self, game_state: &GameState) -> String {
        for lock in self.particle_locks {
            if lock.is_locked(game_state) {
                return "LOCKED".to_string();
            }
        }
        String::new()
    }
}

pub const PARTICLE_TIERS: [ParticleTier; 8] = [
    ParticleTier {
        glyph: "·",
        color: Color::Rgb {
            r: 100,
            g: 150,
            b: 255,
        },
        base_cost: 10.0,
        energy_per_feed: 1.0,
        cost_multiplier: 1.25,
        particle_locks: &[],
        requirements: &[],
    },
    ParticleTier {
        glyph: "✦",
        color: Color::Rgb {
            r: 200,
            g: 100,
            b: 255,
        },
        base_cost: 25.0,
        energy_per_feed: 5.0,
        cost_multiplier: 1.25,
        particle_locks: &[],
        requirements: &[ParticleRequirement {
            tier: 0,
            amount: BigNumber::from_f64_const(5.0),
        }],
    },
    ParticleTier {
        glyph: "●",
        color: Color::Rgb {
            r: 255,
            g: 120,
            b: 80,
        },
        base_cost: 100.0,
        energy_per_feed: 20.0,
        cost_multiplier: 1.25,
        particle_locks: &[],
        requirements: &[ParticleRequirement {
            tier: 1,
            amount: BigNumber::from_f64_const(10.0),
        }],
    },
    ParticleTier {
        glyph: "★",
        color: Color::Rgb {
            r: 255,
            g: 215,
            b: 0,
        },
        base_cost: 500.0,
        energy_per_feed: 250.0,
        cost_multiplier: 1.15,
        particle_locks: &[],
        requirements: &[ParticleRequirement {
            tier: 2,
            amount: BigNumber::from_f64_const(15.0)
        }],
    },
    ParticleTier {
        glyph: "◆",
        color: Color::Rgb {
            r: 0,
            g: 255,
            b: 200,
        },
        base_cost: 2500.0,
        energy_per_feed: 500.0,
        cost_multiplier: 1.25,
        particle_locks: &[&ResearchLock {
            research: "stable_matter_1",
        }],
        requirements: &[ParticleRequirement {
            tier: 3,
            amount: BigNumber::from_f64_const(50.0)
        }],
    },
    ParticleTier {
        glyph: "✧",
        color: Color::Rgb {
            r: 255,
            g: 50,
            b: 200,
        },
        base_cost: 10000.0,
        energy_per_feed: 1500.0,
        cost_multiplier: 1.25,
        particle_locks: &[&ResearchLock {
            research: "stable_matter_2",
        }],
        requirements: &[ParticleRequirement {
            tier: 4,
            amount: BigNumber::from_f64_const(100.0),
        }],
    },
    ParticleTier {
        glyph: "◉",
        color: Color::Rgb {
            r: 150,
            g: 255,
            b: 50,
        },
        base_cost: 50000.0,
        energy_per_feed: 8500.0,
        cost_multiplier: 1.3,
        particle_locks: &[&ResearchLock {
            research: "stable_matter_3",
        }],
        requirements: &[ParticleRequirement {
            tier: 5,
            amount: BigNumber::from_f64_const(150.0)
        }],
    },
    ParticleTier {
        glyph: "✦",
        color: Color::Rgb {
            r: 255,
            g: 255,
            b: 255,
        },
        base_cost: 250000.0,
        energy_per_feed: 60000.0,
        cost_multiplier: 1.5,
        particle_locks: &[&ResearchLock {
            research: "ultimate_matter",
        }],
        requirements: &[ParticleRequirement {
            tier: 6,
            amount: BigNumber::from_f64_const(250.0),
        }],
    },
];
