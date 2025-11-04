use crate::{
    data::{chemistry::create_initial_chemistry_tree, particle::PARTICLE_TIERS, ChemistryTree, ResearchTree}, state::{
        big_number::BigNumber,
        static_state::{DEFY_RELATIVITY_CHANGE, EINSTEIN_WHO_CHANGE, ENERGY_TO_MATTER_COST, ENERGY_TO_MATTER_SCALE, RELATIVITY_EQUATION_CHANGE, START_FEEDING_INTERVAL, WHITE_MATTER_ENERGY_THRESHOLD},
    }
};
// Game state management
use std::fmt;

// Main game state
pub struct GameState {
    pub energy: BigNumber,
    pub matter: BigNumber,

    // Particles by tier (8 tiers)
    pub particles_tier1: BigNumber,
    pub particles_tier2: BigNumber,
    pub particles_tier3: BigNumber,
    pub particles_tier4: BigNumber,
    pub particles_tier5: BigNumber,
    pub particles_tier6: BigNumber,
    pub particles_tier7: BigNumber,
    pub particles_tier8: BigNumber,

    // Feeding system (time-based)
    pub feeding_timer: f64,
    //pub feeding_interval: f64,

    // Black hole upgrades
    pub blackhole_level: u32,
    pub blackhole_multiplier: f64, // 1.0 + (level * 0.2)

    //Research states
    pub research_tree: ResearchTree,

    // Elements (chemistry system)
    pub hydrogen: BigNumber,    // H
    pub helium: BigNumber,      // He
    pub carbon: BigNumber,      // C
    pub nitrogen: BigNumber,    // N
    pub oxygen: BigNumber,      // O
    pub neon: BigNumber,        // Ne
    pub magnesium: BigNumber,   // Mg
    pub silicon: BigNumber,     // Si
    pub sulfur: BigNumber,      // S
    pub iron: BigNumber,        // Fe

    // Chemistry crafting system
    pub chemistry_tree: ChemistryTree,
    pub active_recipe: Option<String>,  // ID of recipe being crafted
    pub crafting_progress: f64,          // Progress in seconds
}

impl GameState {
    pub fn new() -> Self {
        Self {
            energy: BigNumber::from_f64(10.0), // Start with enough for first particle
            matter: BigNumber::from_f64(0.0),
            particles_tier1: BigNumber::zero(),
            particles_tier2: BigNumber::zero(),
            particles_tier3: BigNumber::zero(),
            particles_tier4: BigNumber::zero(),
            particles_tier5: BigNumber::zero(),
            particles_tier6: BigNumber::zero(),
            particles_tier7: BigNumber::zero(),
            particles_tier8: BigNumber::zero(),
            feeding_timer: 0.0,
            //feeding_interval: START_FEEDING_INTERVAL,
            blackhole_level: 0,
            blackhole_multiplier: 1.0,
            research_tree: crate::data::research::create_initial_research_tree(),
            // Initialize elements with zero (for testing, give some starting amounts)
            hydrogen: BigNumber::from_f64(100.0),
            helium: BigNumber::from_f64(50.0),
            carbon: BigNumber::from_f64(25.0),
            nitrogen: BigNumber::from_f64(10.0),
            oxygen: BigNumber::from_f64(30.0),
            neon: BigNumber::from_f64(5.0),
            magnesium: BigNumber::from_f64(3.0),
            silicon: BigNumber::from_f64(8.0),
            sulfur: BigNumber::from_f64(6.0),
            iron: BigNumber::from_f64(12.0),
            
                        // Chemistry system
            chemistry_tree: create_initial_chemistry_tree(),
            active_recipe: Some("hydrogen_fusion".to_string()), // Set first recipe as active for testing
            crafting_progress: 2.5, // Halfway through 5 second craft
        }
    }

    /// Get total particles owned across all tiers
    pub fn total_particles_owned(&self) -> BigNumber {
        self.particles_tier1
            .add(&self.particles_tier2)
            .add(&self.particles_tier3)
            .add(&self.particles_tier4)
            .add(&self.particles_tier5)
            .add(&self.particles_tier6)
            .add(&self.particles_tier7)
            .add(&self.particles_tier8)
    }

    /// Get particles for a specific tier (0-indexed)
    pub fn get_tier_particles(&self, tier: usize) -> BigNumber {
        match tier {
            0 => self.particles_tier1,
            1 => self.particles_tier2,
            2 => self.particles_tier3,
            3 => self.particles_tier4,
            4 => self.particles_tier5,
            5 => self.particles_tier6,
            6 => self.particles_tier7,
            7 => self.particles_tier8,
            _ => BigNumber::zero(),
        }
    }

    /// Set particles for a specific tier
    fn set_tier_particles(&mut self, tier: usize, value: BigNumber) {
        match tier {
            0 => self.particles_tier1 = value,
            1 => self.particles_tier2 = value,
            2 => self.particles_tier3 = value,
            3 => self.particles_tier4 = value,
            4 => self.particles_tier5 = value,
            5 => self.particles_tier6 = value,
            6 => self.particles_tier7 = value,
            7 => self.particles_tier8 = value,
            _ => {}
        }
    }

    /// Get cost for a specific tier
    pub fn get_tier_cost(&self, tier: usize) -> BigNumber {
        if tier >= 8 {
            return BigNumber::zero();
        }

        let tier_def = PARTICLE_TIERS[tier];
        let owned = self.get_tier_particles(tier);

        if owned.mantissa == 0.0 {
            return BigNumber::from_f64(tier_def.base_cost);
        }

        let owned_value = owned.mantissa * 10_f64.powi(owned.exponent);
        let cost_multiplier = tier_def.cost_multiplier.powf(owned_value.min(1000.0));

        let raw_cost = tier_def.base_cost * cost_multiplier;

        // Always ceil to whole number to avoid fractional costs
        BigNumber::from_f64(raw_cost.ceil())
    }

    // Get required previous tier particles to unlock this tier
    pub fn get_tier_requirement(&self, tier: usize) -> BigNumber {
        if tier == 0 {
            return BigNumber::zero(); // First tier has no requirement
        }

        // Calculate requirement: similar to cost scaling, starting at 1 for tier 2
        let base_requirement = 1.0;
        let requirement_multiplier = 3.25_f64.powi((tier - 1) as i32);
        BigNumber::from_f64((base_requirement * requirement_multiplier).ceil())
    }

    /// Check if tier can be purchased (has enough energy AND previous tier particles)
    pub fn can_buy_tier(&self, tier: usize) -> bool {
        if tier >= 8 {
            return false;
        }

        // Check energy cost
        if !self.energy.can_afford(&self.get_tier_cost(tier)) {
            return false;
        }

        // Check requirement
        if !PARTICLE_TIERS[tier].are_requirements_met(self) {
            return false;
        }

        // Check if unlocked
        if !PARTICLE_TIERS[tier].is_unlocked(self) {
            return false;
        }

        true
    }

    pub fn buy_particle(&mut self, tier: usize) -> bool {
        if !self.can_buy_tier(tier) {
            return false;
        }

        let cost = self.get_tier_cost(tier);
        self.energy = self.energy.subtract(&cost);
        let current = self.get_tier_particles(tier);
        self.set_tier_particles(tier, current.add(&BigNumber::from_f64(1.0)));
        true
    }

    // Get cost for black hole upgrade
    pub fn get_blackhole_upgrade_cost(&self) -> BigNumber {
        let base_cost = 1000.0;
        let multiplier = 2.0_f64.powi(self.blackhole_level as i32);
        BigNumber::from_f64((base_cost * multiplier).ceil())
    }

    // Check if can afford black hole upgrade
    pub fn can_upgrade_blackhole(&self) -> bool {
        self.energy.can_afford(&self.get_blackhole_upgrade_cost())
    }

    // Upgrade black hole (increases multiplier by 0.2)
    pub fn upgrade_blackhole(&mut self) -> bool {
        if !self.can_upgrade_blackhole() {
            return false;
        }

        let cost = self.get_blackhole_upgrade_cost();
        self.energy = self.energy.subtract(&cost);
        self.blackhole_level += 1;
        self.blackhole_multiplier = 1.0 + (self.blackhole_level as f64 * 0.2);
        true
    }

    pub fn add_energy(&mut self, amount: BigNumber) {
        self.energy = self.energy.add(&amount);
    }

    // Get feeding interval (can be modified by research later)
    pub fn get_feeding_interval(&self) -> f64 {
        let interval = START_FEEDING_INTERVAL;

        // Research effects
        let interval = interval
            + if self.research_tree.is_unlocked("defy_relativity") {
                DEFY_RELATIVITY_CHANGE
            } else {
                0.0
            }
            + if self.research_tree.is_unlocked("relativity_equation") {
                RELATIVITY_EQUATION_CHANGE
            } else {
                0.0
            }
            + if self.research_tree.is_unlocked("einstein_who") {
                EINSTEIN_WHO_CHANGE
            } else {
                0.0
            };

        interval
    }

    // Update feeding timer and generate energy when interval is reached
    pub fn update_feeding(&mut self, delta_time: f64) {
        self.feeding_timer += delta_time;

        if self.feeding_timer >= self.get_feeding_interval() {
            self.feeding_timer -= self.get_feeding_interval();

            // Generate energy from all owned particles, apply black hole multiplier
            let mut total_energy = 0.0;

            for tier_idx in 0..8 {
                let owned = self.get_tier_particles(tier_idx);
                let owned_value = owned.mantissa * 10_f64.powi(owned.exponent);
                let energy_per_feed = PARTICLE_TIERS[tier_idx].energy_per_feed;
                total_energy += owned_value * energy_per_feed;
            }

            // Apply black hole multiplier
            total_energy *= self.blackhole_multiplier;

            if total_energy > 0.0 {
                self.add_energy(BigNumber::from_f64(total_energy));
            }
        }
    }

    // Get total energy per feeding interval (with multiplier applied)
    pub fn get_energy_per_interval(&self) -> f64 {
        let mut total = 0.0;
        for tier_idx in 0..8 {
            let owned = self.get_tier_particles(tier_idx);
            let owned_value = owned.mantissa * 10_f64.powi(owned.exponent);
            total += owned_value * PARTICLE_TIERS[tier_idx].energy_per_feed;
        }
        total * self.blackhole_multiplier
    }

    // Get feeding progress as a percentage (0.0 to 1.0)
    pub fn get_feeding_progress(&self) -> f64 {
        (self.feeding_timer / self.get_feeding_interval()).min(1.0)
    }

    // Add matter directly
    pub fn add_matter(&mut self, amount: BigNumber) {
        self.matter = self.matter.add(&amount);
    }

    // Spend matter
    pub fn spend_matter(&mut self, amount: &BigNumber) -> bool {
        if self.matter.can_afford(amount) {
            self.matter = self.matter.subtract(amount);
            true
        } else {
            false
        }
    }

    // Calculate how much matter can be collected based on current energy
    // Formula: energy threshold increases exponentially
    pub fn calculate_matter_gain(&self) -> BigNumber {
        let energy_value = self.energy.mantissa * 10_f64.powi(self.energy.exponent);

        if energy_value < ENERGY_TO_MATTER_COST {
            return BigNumber::zero();
        }

        // Calculate how many matter points can be gained
        // Using a diminishing returns formula: matter = floor(sqrt(energy / 500000))
        let matter_count = (energy_value / (ENERGY_TO_MATTER_COST * ENERGY_TO_MATTER_SCALE))
            .sqrt()
            .floor();

        if self.research_tree.is_unlocked("matter_production") {
            return BigNumber::from_f64(matter_count * 2.0);
        }

        BigNumber::from_f64(matter_count.max(0.0))
    }

    // Check if player can collect matter (has at least 1M energy)
    pub fn can_collect_matter(&self) -> bool {
        let matter_gain = self.calculate_matter_gain();
        matter_gain.mantissa >= 1.0
    }

    // Perform matter collection (prestige/reset)
    // - Gain matter based on energy
    // - Reset energy to 10
    // - Reset all particles to 0
    // - Keep black hole level and multiplier
    // - Keep matter and research progress
    pub fn collect_matter(&mut self) -> BigNumber {
        let matter_gain = self.calculate_matter_gain();

        if matter_gain.mantissa == 0.0 {
            return BigNumber::zero();
        }

        // Add the gained matter
        self.add_matter(matter_gain);

        // Reset energy to starting value
        self.energy = BigNumber::from_f64(10.0);

        // Reset all particles
        self.particles_tier1 = BigNumber::zero();
        self.particles_tier2 = BigNumber::zero();
        self.particles_tier3 = BigNumber::zero();
        self.particles_tier4 = BigNumber::zero();
        self.particles_tier5 = BigNumber::zero();
        self.particles_tier6 = BigNumber::zero();
        self.particles_tier7 = BigNumber::zero();
        self.particles_tier8 = BigNumber::zero();

        // Reset feeding timer
        self.feeding_timer = 0.0;
        
        matter_gain
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}
