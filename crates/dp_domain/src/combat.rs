//! Damage math shared by towers, zombies and skills.

/// Applies flat armor using `damage * softening / (softening + armor)`.
///
/// Armor-piercing attacks skip the reduction entirely.
pub fn effective_damage(base: f32, armor: f32, ignores_armor: bool, softening: f32) -> f32 {
    if base <= 0.0 {
        return 0.0;
    }
    if ignores_armor || armor <= 0.0 || softening <= 0.0 {
        return base;
    }
    base * softening / (softening + armor)
}
