//! Language tables and lookup with fallback.

use std::collections::HashMap;

/// Strings for one language.
#[derive(Debug, Default, Clone)]
pub struct LocaleTable {
    entries: HashMap<String, String>,
}

impl LocaleTable {
    /// Creates an empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds a table from `(key, value)` pairs.
    pub fn from_pairs<K, V>(pairs: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<String>,
        V: Into<String>,
    {
        let entries = pairs
            .into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect();
        Self { entries }
    }

    /// Adds or replaces one string.
    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.entries.insert(key.into(), value.into());
    }

    /// Looks up a string.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    /// Number of strings in the table.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the table has no strings.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Copies every entry from `other`, replacing duplicates.
    pub fn merge(&mut self, other: &LocaleTable) {
        for (key, value) in &other.entries {
            self.entries.insert(key.clone(), value.clone());
        }
    }
}

/// Resolves keys against an active language and an optional fallback.
#[derive(Debug, Clone)]
pub struct Localizer {
    active: String,
    fallback: Option<String>,
    tables: HashMap<String, LocaleTable>,
}

impl Localizer {
    /// Creates a localizer with one active language and no tables yet.
    pub fn new(active: impl Into<String>) -> Self {
        Self {
            active: active.into(),
            fallback: None,
            tables: HashMap::new(),
        }
    }

    /// Sets the language consulted when a key is missing.
    pub fn set_fallback(&mut self, language: impl Into<String>) {
        self.fallback = Some(language.into());
    }

    /// Registers a language table.
    pub fn add_table(&mut self, language: impl Into<String>, table: LocaleTable) {
        self.tables.insert(language.into(), table);
    }

    /// Switches the active language.
    pub fn set_active(&mut self, language: impl Into<String>) {
        self.active = language.into();
    }

    /// Current active language.
    pub fn active(&self) -> &str {
        &self.active
    }

    /// Resolves `key`, returning the key itself when no language has it.
    pub fn tr<'a>(&'a self, key: &'a str) -> &'a str {
        if let Some(value) = self.lookup(&self.active, key) {
            return value;
        }
        if let Some(fallback) = &self.fallback {
            if let Some(value) = self.lookup(fallback, key) {
                return value;
            }
        }
        key
    }

    fn lookup<'a>(&'a self, language: &str, key: &'a str) -> Option<&'a str> {
        self.tables.get(language).and_then(|table| table.get(key))
    }
}
