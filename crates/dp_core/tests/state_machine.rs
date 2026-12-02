//! Integration tests for the `state_machine` module.

use dp_core::state_machine::StateMachine;
use dp_core::CoreError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Menu,
    Playing,
    Paused,
    GameOver,
}

#[test]
fn starts_in_initial_state() {
    let machine = StateMachine::new(Screen::Menu);
    assert_eq!(machine.current(), Screen::Menu);
}

#[test]
fn allowed_transition_updates_state() {
    let mut machine = StateMachine::new(Screen::Menu);
    machine.allow(Screen::Menu, Screen::Playing);

    assert!(machine.can_transition(Screen::Playing));
    assert_eq!(machine.transition(Screen::Playing), Ok(()));
    assert_eq!(machine.current(), Screen::Playing);
}

#[test]
fn forbidden_transition_is_rejected() {
    let mut machine = StateMachine::new(Screen::Menu);

    assert_eq!(
        machine.transition(Screen::Playing),
        Err(CoreError::InvalidTransition)
    );
    assert_eq!(machine.current(), Screen::Menu);
}

#[test]
fn transitions_are_directional() {
    let mut machine = StateMachine::new(Screen::Playing);
    machine.allow(Screen::Playing, Screen::Paused);
    machine.allow(Screen::Paused, Screen::Playing);

    assert!(machine.transition(Screen::Paused).is_ok());
    assert!(machine.transition(Screen::Playing).is_ok());
    assert!(machine.transition(Screen::Paused).is_ok());

    machine.allow(Screen::Paused, Screen::GameOver);
    machine
        .transition(Screen::GameOver)
        .expect("transition is allowed");
    assert_eq!(
        machine.transition(Screen::Paused),
        Err(CoreError::InvalidTransition)
    );
}

#[test]
fn self_transition_must_be_registered() {
    let mut machine = StateMachine::new(Screen::Menu);
    assert!(!machine.can_transition(Screen::Menu));
    machine.allow(Screen::Menu, Screen::Menu);
    assert!(machine.transition(Screen::Menu).is_ok());
}
