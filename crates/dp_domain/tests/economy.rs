//! Tests for the wallet and incremental formulas.

mod common;

use dp_core::big_num::BigNum;
use dp_domain::economy::{
    level_multiplier, offline_income, prestige_multiplier, prestige_points, upgrade_cost, Wallet,
};
use dp_domain::error::DomainError;

#[test]
fn wallet_starts_from_balance_values() {
    let wallet = Wallet::new(&common::balance());
    assert_eq!(wallet.scrap(), BigNum::from_u64(1_000));
    assert_eq!(wallet.fuel(), BigNum::from_u64(100));
    assert_eq!(wallet.medkits(), 2);
    assert_eq!(wallet.survivor_points(), 0);
}

#[test]
fn spending_scrap_fails_cleanly_when_poor() {
    let mut wallet = Wallet::new(&common::balance());
    let cost = BigNum::from_u64(400);

    assert_eq!(wallet.spend_scrap(&cost), Ok(()));
    assert_eq!(wallet.scrap(), BigNum::from_u64(600));
    assert_eq!(
        wallet.spend_scrap(&BigNum::from_u64(700)),
        Err(DomainError::InsufficientScrap)
    );
    assert_eq!(wallet.scrap(), BigNum::from_u64(600));
}

#[test]
fn fuel_and_medkits_are_spent_atomically() {
    let mut wallet = Wallet::new(&common::balance());
    assert_eq!(wallet.spend_fuel(40.0), Ok(()));
    assert_eq!(wallet.fuel(), BigNum::from_u64(60));
    assert_eq!(wallet.spend_fuel(100.0), Err(DomainError::InsufficientFuel));

    assert_eq!(wallet.spend_medkit(), Ok(()));
    assert_eq!(wallet.medkits(), 1);
    assert_eq!(wallet.spend_medkit(), Ok(()));
    assert!(wallet.spend_medkit().is_err());
}

#[test]
fn upgrade_cost_grows_with_level() {
    let first = upgrade_cost(100.0, 1.15, 1);
    let second = upgrade_cost(100.0, 1.15, 2);
    assert_eq!(first, BigNum::from_u64(115));
    assert!(second > first);
}

#[test]
fn offline_income_is_capped_and_scaled() {
    let per_second = BigNum::from_u64(10);
    let earned = offline_income(&per_second, 100, 50, 0.5);
    assert_eq!(earned, BigNum::from_u64(250));
}

#[test]
fn prestige_points_use_floor_square_root() {
    let total = BigNum::from_u64(4_000_000);
    assert_eq!(prestige_points(&total, 1_000_000.0), 2);
    assert_eq!(prestige_points(&BigNum::ZERO, 1_000_000.0), 0);
}

#[test]
fn prestige_multiplier_scales_linearly() {
    assert!((prestige_multiplier(2, 0.1) - 1.2).abs() < 1e-9);
    assert!((prestige_multiplier(0, 0.1) - 1.0).abs() < 1e-9);
}

#[test]
fn level_multiplier_compounds_per_level() {
    assert!((level_multiplier(1, 1.12) - 1.0).abs() < 1e-9);
    assert!((level_multiplier(3, 1.12) - 1.12_f64.powi(2)).abs() < 1e-9);
}
