use crate::state::game_state::ParticleTier;

pub const PARTICLE_TIERS: [ParticleTier; 8] = [
    ParticleTier {
        base_cost: 10.0,
        energy_per_feed: 1.0,
        cost_multiplier: 1.25,
    },
    ParticleTier {
        base_cost: 25.0,
        energy_per_feed: 5.0,
        cost_multiplier: 1.25,
    },
    ParticleTier {
        base_cost: 100.0,
        energy_per_feed: 20.0,
        cost_multiplier: 1.25,
    },
    ParticleTier {
        base_cost: 500.0,
        energy_per_feed: 250.0,
        cost_multiplier: 1.15,
    },
    ParticleTier {
        base_cost: 2500.0,
        energy_per_feed: 500.0,
        cost_multiplier: 1.25,
    },
    ParticleTier {
        base_cost: 10000.0,
        energy_per_feed: 1500.0,
        cost_multiplier: 1.25,
    },
    ParticleTier {
        base_cost: 50000.0,
        energy_per_feed: 8500.0,
        cost_multiplier: 1.3,
    },
    ParticleTier {
        base_cost: 250000.0,
        energy_per_feed: 60000.0,
        cost_multiplier: 1.5,
    },
];
