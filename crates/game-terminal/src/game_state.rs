/// Game state management for Idle Blackhole
/// Handles large numbers that can grow exponentially in idle games

use std::fmt;

/// Large number representation for idle game values
/// Can represent numbers up to ~10^308 using f64
#[derive(Clone, Copy, Debug)]
pub struct BigNumber {
    /// Mantissa (the significant digits)
    pub mantissa: f64,
    /// Exponent (power of 10)
    pub exponent: i32,
}

impl BigNumber {
    pub fn new(mantissa: f64, exponent: i32) -> Self {
        let mut num = Self { mantissa, exponent };
        num.normalize();
        num
    }

    pub fn zero() -> Self {
        Self {
            mantissa: 0.0,
            exponent: 0,
        }
    }

    pub fn from_f64(value: f64) -> Self {
        if value == 0.0 {
            return Self::zero();
        }

        let exponent = value.abs().log10().floor() as i32;
        let mantissa = value / 10_f64.powi(exponent);

        Self::new(mantissa, exponent)
    }

    /// Normalize the number to keep mantissa between 1.0 and 10.0
    fn normalize(&mut self) {
        if self.mantissa == 0.0 {
            self.exponent = 0;
            return;
        }

        while self.mantissa.abs() >= 10.0 {
            self.mantissa /= 10.0;
            self.exponent += 1;
        }

        while self.mantissa.abs() < 1.0 && self.mantissa != 0.0 {
            self.mantissa *= 10.0;
            self.exponent -= 1;
        }
    }

    pub fn add(&self, other: &BigNumber) -> BigNumber {
        if self.mantissa == 0.0 {
            return *other;
        }
        if other.mantissa == 0.0 {
            return *self;
        }

        let exp_diff = self.exponent - other.exponent;

        if exp_diff.abs() > 15 {
            // If difference is too large, just return the larger number
            if exp_diff > 0 {
                *self
            } else {
                *other
            }
        } else {
            // When adding, we align to the smaller exponent
            let (mantissa, base_exponent) = if exp_diff >= 0 {
                // self has larger exponent, align self to other's exponent
                (self.mantissa * 10_f64.powi(exp_diff) + other.mantissa, other.exponent)
            } else {
                // other has larger exponent, align other to self's exponent
                (self.mantissa + other.mantissa * 10_f64.powi(-exp_diff), self.exponent)
            };
            BigNumber::new(mantissa, base_exponent)
        }
    }

    pub fn multiply(&self, other: &BigNumber) -> BigNumber {
        BigNumber::new(
            self.mantissa * other.mantissa,
            self.exponent + other.exponent,
        )
    }

    pub fn can_afford(&self, cost: &BigNumber) -> bool {
        if self.exponent > cost.exponent {
            true
        } else if self.exponent < cost.exponent {
            false
        } else {
            self.mantissa >= cost.mantissa
        }
    }

    pub fn subtract(&self, other: &BigNumber) -> BigNumber {
        if other.mantissa == 0.0 {
            return *self;
        }

        let exp_diff = self.exponent - other.exponent;

        if exp_diff > 15 {
            return *self;
        }

        // When subtracting, align to the smaller exponent (same as addition)
        let (mantissa, base_exponent) = if exp_diff >= 0 {
            // self has larger exponent, align self to other's exponent
            (self.mantissa * 10_f64.powi(exp_diff) - other.mantissa, other.exponent)
        } else {
            // other has larger exponent, align other to self's exponent
            (self.mantissa - other.mantissa * 10_f64.powi(-exp_diff), self.exponent)
        };

        let mut result = BigNumber::new(mantissa, base_exponent);
        if result.mantissa < 0.0 {
            result = BigNumber::zero();
        }
        result
    }
}

impl fmt::Display for BigNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.mantissa == 0.0 {
            return write!(f, "0");
        }

        if self.exponent < 6 {
            // For small numbers, display normally
            let value = self.mantissa * 10_f64.powi(self.exponent);
            if self.exponent < 0 {
                write!(f, "{:.2}", value)
            } else {
                write!(f, "{:.0}", value)
            }
        } else {
            // For large numbers, use scientific notation with suffix
            let suffixes = [
                ("", 0),
                ("K", 3),
                ("M", 6),
                ("B", 9),
                ("T", 12),
                ("Qa", 15),
                ("Qi", 18),
                ("Sx", 21),
                ("Sp", 24),
                ("Oc", 27),
                ("No", 30),
                ("Dc", 33),
            ];

            for i in (0..suffixes.len()).rev() {
                if self.exponent >= suffixes[i].1 {
                    let adjusted_mantissa =
                        self.mantissa * 10_f64.powi(self.exponent - suffixes[i].1);
                    return write!(f, "{:.2}{}", adjusted_mantissa, suffixes[i].0);
                }
            }

            // For extremely large numbers, fall back to scientific notation
            write!(f, "{:.2}e{}", self.mantissa, self.exponent)
        }
    }
}

/// Particle tier definition
#[derive(Clone, Copy, Debug)]
pub struct ParticleTier {
    pub base_cost: f64,
    pub energy_per_feed: f64,
    pub cost_multiplier: f64,
}

/// Main game state
pub struct GameState {
    pub energy: BigNumber,
    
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
    pub feeding_interval: f64,
    
    // Tier definitions
    pub tiers: [ParticleTier; 8],
    
    // Black hole upgrades
    pub blackhole_level: u32,
    pub blackhole_multiplier: f64, // 1.0 + (level * 0.2)
}

impl GameState {
    pub fn new() -> Self {
        Self {
            energy: BigNumber::from_f64(10.0), // Start with enough for first particle
            particles_tier1: BigNumber::zero(),
            particles_tier2: BigNumber::zero(),
            particles_tier3: BigNumber::zero(),
            particles_tier4: BigNumber::zero(),
            particles_tier5: BigNumber::zero(),
            particles_tier6: BigNumber::zero(),
            particles_tier7: BigNumber::zero(),
            particles_tier8: BigNumber::zero(),
            feeding_timer: 0.0,
            feeding_interval: 2.0, // Feed every 2 seconds
            tiers: [
                ParticleTier { base_cost: 10.0, energy_per_feed: 1.0, cost_multiplier: 1.25 },
                ParticleTier { base_cost: 25.0, energy_per_feed: 5.0, cost_multiplier: 1.25 },
                ParticleTier { base_cost: 100.0, energy_per_feed: 20.0, cost_multiplier: 1.25 },
                ParticleTier { base_cost: 500.0, energy_per_feed: 100.0, cost_multiplier: 1.25 },
                ParticleTier { base_cost: 2500.0, energy_per_feed: 500.0, cost_multiplier: 1.25 },
                ParticleTier { base_cost: 10000.0, energy_per_feed: 1500.0, cost_multiplier: 1.25 },
                ParticleTier { base_cost: 50000.0, energy_per_feed: 8500.0, cost_multiplier: 1.3 },
                ParticleTier { base_cost: 250000.0, energy_per_feed: 60000.0, cost_multiplier: 1.5 },
            ],
            blackhole_level: 0,
            blackhole_multiplier: 1.0,
        }
    }
    
    /// Get total particles owned across all tiers
    pub fn total_particles_owned(&self) -> BigNumber {
        self.particles_tier1
            .add(&self.particles_tier2)
            .add(&self.particles_tier3)
            .add(&self.particles_tier4)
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
        
        let tier_def = &self.tiers[tier];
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

    /// Get energy generated per feeding interval for a specific tier
    pub fn get_tier_energy(&self, tier: usize) -> f64 {
        if tier >= 8 {
            return 0.0;
        }
        self.tiers[tier].energy_per_feed
    }
    
    /// Get required previous tier particles to unlock this tier
    pub fn get_tier_requirement(&self, tier: usize) -> BigNumber {
        if tier == 0 {
            return BigNumber::zero(); // First tier has no requirement
        }
        
        // Calculate requirement: similar to cost scaling, starting at 1 for tier 2
        let base_requirement = 1.0;
        let requirement_multiplier = 3.75_f64.powi((tier - 1) as i32);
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
        
        // Check previous tier requirement (tier 1 has no requirement)
        if tier > 0 {
            let previous_tier_particles = self.get_tier_particles(tier - 1);
            let requirement = self.get_tier_requirement(tier);
            
            if !previous_tier_particles.can_afford(&requirement) {
                return false;
            }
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
    
    /// Get cost for black hole upgrade
    pub fn get_blackhole_upgrade_cost(&self) -> BigNumber {
        let base_cost = 1000.0;
        let multiplier = 2.0_f64.powi(self.blackhole_level as i32);
        BigNumber::from_f64((base_cost * multiplier).ceil())
    }
    
    /// Check if can afford black hole upgrade
    pub fn can_upgrade_blackhole(&self) -> bool {
        self.energy.can_afford(&self.get_blackhole_upgrade_cost())
    }
    
    /// Upgrade black hole (increases multiplier by 0.2)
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

    /// Update feeding timer and generate energy when interval is reached
    pub fn update_feeding(&mut self, delta_time: f64) {
        self.feeding_timer += delta_time;
        
        if self.feeding_timer >= self.feeding_interval {
            self.feeding_timer -= self.feeding_interval;
            
            // Generate energy from all owned particles, apply black hole multiplier
            let mut total_energy = 0.0;
            
            for tier_idx in 0..8 {
                let owned = self.get_tier_particles(tier_idx);
                let owned_value = owned.mantissa * 10_f64.powi(owned.exponent);
                let energy_per_feed = self.tiers[tier_idx].energy_per_feed;
                total_energy += owned_value * energy_per_feed;
            }
            
            // Apply black hole multiplier
            total_energy *= self.blackhole_multiplier;
            
            if total_energy > 0.0 {
                self.add_energy(BigNumber::from_f64(total_energy));
            }
        }
    }
    
    /// Get total energy per feeding interval (with multiplier applied)
    pub fn get_energy_per_interval(&self) -> f64 {
        let mut total = 0.0;
        for tier_idx in 0..8 {
            let owned = self.get_tier_particles(tier_idx);
            let owned_value = owned.mantissa * 10_f64.powi(owned.exponent);
            total += owned_value * self.tiers[tier_idx].energy_per_feed;
        }
        total * self.blackhole_multiplier
    }
    
    /// Get feeding progress as a percentage (0.0 to 1.0)
    pub fn get_feeding_progress(&self) -> f64 {
        (self.feeding_timer / self.feeding_interval).min(1.0)
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}
