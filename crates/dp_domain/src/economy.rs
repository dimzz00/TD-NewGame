//! Scrap wallet and incremental economy formulas.

use dp_core::big_num::BigNum;

use crate::content::Balance;
use crate::error::{DomainError, DomainResult};

/// All persistent currencies of one profile.
#[derive(Debug, Clone, PartialEq)]
pub struct Wallet {
    scrap: BigNum,
    fuel: BigNum,
    medkits: u32,
    survivor_points: u64,
    blueprints: u32,
}

impl Wallet {
    /// Creates a wallet from the starting values in `balance`.
    pub fn new(balance: &Balance) -> Self {
        Self {
            scrap: BigNum::from_f64(balance.starting_scrap).unwrap_or(BigNum::ZERO),
            fuel: BigNum::from_f64(balance.starting_fuel).unwrap_or(BigNum::ZERO),
            medkits: balance.starting_medkits,
            survivor_points: 0,
            blueprints: 0,
        }
    }

    /// Current scrap.
    pub fn scrap(&self) -> BigNum {
        self.scrap
    }

    /// Current fuel.
    pub fn fuel(&self) -> BigNum {
        self.fuel
    }

    /// Current medkits.
    pub fn medkits(&self) -> u32 {
        self.medkits
    }

    /// Current prestige points.
    pub fn survivor_points(&self) -> u64 {
        self.survivor_points
    }

    /// Current blueprints.
    pub fn blueprints(&self) -> u32 {
        self.blueprints
    }

    /// Adds scrap.
    pub fn add_scrap(&mut self, amount: BigNum) {
        self.scrap = self.scrap + amount;
    }

    /// Adds fuel.
    pub fn add_fuel(&mut self, amount: BigNum) {
        self.fuel = self.fuel + amount;
    }

    /// Adds medkits.
    pub fn add_medkits(&mut self, amount: u32) {
        self.medkits = self.medkits.saturating_add(amount);
    }

    /// Adds blueprints.
    pub fn add_blueprints(&mut self, amount: u32) {
        self.blueprints = self.blueprints.saturating_add(amount);
    }

    /// Adds prestige points.
    pub fn add_survivor_points(&mut self, amount: u64) {
        self.survivor_points = self.survivor_points.saturating_add(amount);
    }

    /// Whether the wallet can pay `cost` scrap.
    pub fn can_afford(&self, cost: &BigNum) -> bool {
        self.scrap >= *cost
    }

    /// Deducts scrap, or fails without changing the balance.
    pub fn spend_scrap(&mut self, cost: &BigNum) -> DomainResult<()> {
        if !self.can_afford(cost) {
            return Err(DomainError::InsufficientScrap);
        }
        self.scrap = self.scrap - *cost;
        Ok(())
    }

    /// Deducts fuel, or fails without changing the balance.
    pub fn spend_fuel(&mut self, amount: f32) -> DomainResult<()> {
        let cost = BigNum::from_f64(amount as f64).unwrap_or(BigNum::ZERO);
        if self.fuel < cost {
            return Err(DomainError::InsufficientFuel);
        }
        self.fuel = self.fuel - cost;
        Ok(())
    }

    /// Consumes one medkit, or fails when empty.
    pub fn spend_medkit(&mut self) -> DomainResult<()> {
        if self.medkits == 0 {
            return Err(DomainError::NoMedkits);
        }
        self.medkits -= 1;
        Ok(())
    }
}

/// Cost of upgrading from `current_level` to the next level.
pub fn upgrade_cost(base_cost: f64, growth: f64, current_level: u32) -> BigNum {
    let exponent = i32::try_from(current_level).unwrap_or(i32::MAX);
    let cost = base_cost * growth.powi(exponent);
    BigNum::from_f64(cost).unwrap_or(BigNum::ZERO)
}

/// Scrap earned while offline, capped and scaled by research efficiency.
pub fn offline_income(
    per_second: &BigNum,
    elapsed_seconds: u64,
    cap_seconds: u64,
    efficiency: f64,
) -> BigNum {
    let seconds = elapsed_seconds.min(cap_seconds);
    let efficiency = BigNum::from_f64(efficiency).unwrap_or(BigNum::ZERO);
    *per_second * BigNum::from_u64(seconds) * efficiency
}

/// Prestige points granted for lifetime scrap.
pub fn prestige_points(total_scrap: &BigNum, divisor: f64) -> u64 {
    if divisor <= 0.0 || total_scrap.is_zero() {
        return 0;
    }
    let points = (total_scrap.to_f64() / divisor).max(0.0).sqrt().floor();
    if points.is_finite() && points < u64::MAX as f64 {
        points as u64
    } else {
        u64::MAX
    }
}

/// Permanent income multiplier granted by survivor points.
pub fn prestige_multiplier(points: u64, bonus_per_point: f64) -> f64 {
    1.0 + points as f64 * bonus_per_point
}

/// Damage multiplier for a tower at `level`.
pub fn level_multiplier(level: u32, growth: f64) -> f64 {
    growth.powi(level.saturating_sub(1) as i32)
}
