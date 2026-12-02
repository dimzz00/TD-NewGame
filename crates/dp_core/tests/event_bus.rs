//! Integration tests for the `event_bus` module.

use std::cell::RefCell;
use std::rc::Rc;

use dp_core::event_bus::EventBus;

#[test]
fn published_events_drain_in_order() {
    let mut bus = EventBus::new();
    bus.publish("first");
    bus.publish("second");
    assert_eq!(bus.len(), 2);

    let drained: Vec<_> = bus.drain().collect();
    assert_eq!(drained, vec!["first", "second"]);
    assert!(bus.is_empty());
}

#[test]
fn subscribers_receive_events_on_flush() {
    let mut bus = EventBus::new();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);

    bus.subscribe(move |event: &i32| sink.borrow_mut().push(*event));
    bus.publish(1);
    bus.publish(2);
    bus.flush();

    assert_eq!(*seen.borrow(), vec![1, 2]);
    assert!(bus.is_empty());
}

#[test]
fn every_subscriber_receives_each_event() {
    let mut bus = EventBus::new();
    let first = Rc::new(RefCell::new(0_usize));
    let second = Rc::new(RefCell::new(0_usize));

    let first_sink = Rc::clone(&first);
    bus.subscribe(move |_: &u8| *first_sink.borrow_mut() += 1);
    let second_sink = Rc::clone(&second);
    bus.subscribe(move |_: &u8| *second_sink.borrow_mut() += 1);

    bus.publish(7);
    bus.publish(8);
    bus.flush();

    assert_eq!(*first.borrow(), 2);
    assert_eq!(*second.borrow(), 2);
}

#[test]
fn empty_bus_flush_is_a_noop() {
    let mut bus: EventBus<u8> = EventBus::new();
    assert!(bus.is_empty());
    bus.flush();
    assert!(bus.is_empty());
}
