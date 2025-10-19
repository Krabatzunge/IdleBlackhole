use crate::state::big_number::BigNumber;

pub const ENERGY_TO_MATTER_COST: f64 = 1_000_000.0;
pub const ENERGY_TO_MATTER_SCALE: f64 = 0.5;
pub const START_FEEDING_INTERVAL: f64 = 5.0; // seconds
pub const DEFY_RELATIVITY_CHANGE: f64 = -1.0; // seconds
pub const RELATIVITY_EQUATION_CHANGE: f64 = -1.5; // seconds
pub const EINSTEIN_WHO_CHANGE: f64 = -2.0; // seconds
pub const WHITE_MATTER_ENERGY_THRESHOLD: BigNumber = BigNumber {mantissa: 1.0, exponent: 12};