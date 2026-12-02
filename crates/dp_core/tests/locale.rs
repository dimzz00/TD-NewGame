//! Integration tests for the `locale` module.

use dp_core::locale::{LocaleTable, Localizer};

fn english() -> LocaleTable {
    LocaleTable::from_pairs([("play", "Play"), ("quit", "Quit")])
}

fn indonesian() -> LocaleTable {
    LocaleTable::from_pairs([("play", "Mulai")])
}

#[test]
fn table_reads_inserted_values() {
    let mut table = LocaleTable::new();
    table.insert("wave", "Wave");
    assert_eq!(table.get("wave"), Some("Wave"));
    assert_eq!(table.get("missing"), None);
    assert_eq!(table.len(), 1);
    assert!(!table.is_empty());
}

#[test]
fn merge_overrides_duplicate_keys() {
    let mut table = english();
    table.merge(&LocaleTable::from_pairs([("quit", "Exit")]));
    assert_eq!(table.get("quit"), Some("Exit"));
    assert_eq!(table.get("play"), Some("Play"));
}

#[test]
fn localizer_uses_active_language() {
    let mut localizer = Localizer::new("id");
    localizer.add_table("id", indonesian());
    localizer.add_table("en", english());

    assert_eq!(localizer.tr("play"), "Mulai");
    assert_eq!(localizer.active(), "id");
}

#[test]
fn localizer_falls_back_to_secondary_language() {
    let mut localizer = Localizer::new("id");
    localizer.set_fallback("en");
    localizer.add_table("id", indonesian());
    localizer.add_table("en", english());

    assert_eq!(localizer.tr("play"), "Mulai");
    assert_eq!(localizer.tr("quit"), "Quit");
}

#[test]
fn localizer_returns_key_when_missing() {
    let localizer = Localizer::new("en");
    assert_eq!(localizer.tr("unknown.key"), "unknown.key");
}

#[test]
fn switching_active_language_changes_lookup() {
    let mut localizer = Localizer::new("en");
    localizer.add_table("id", indonesian());
    localizer.add_table("en", english());

    assert_eq!(localizer.tr("play"), "Play");
    localizer.set_active("id");
    assert_eq!(localizer.tr("play"), "Mulai");
}
