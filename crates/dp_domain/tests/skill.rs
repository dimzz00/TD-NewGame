//! Tests for active skill cooldowns.

mod common;

use dp_domain::skill::ActiveSkill;

#[test]
fn skills_start_ready_and_enter_cooldown() {
    let mut skill = ActiveSkill::new(common::skill_def());
    assert!(skill.ready());
    assert!(skill.trigger());
    assert!(!skill.ready());
    assert!(!skill.trigger());
}

#[test]
fn cooldown_expires_after_data_duration() {
    let mut skill = ActiveSkill::new(common::skill_def());
    skill.trigger();
    skill.tick(0.5);
    assert!(!skill.ready());
    skill.tick(0.5);
    assert!(skill.ready());
}
