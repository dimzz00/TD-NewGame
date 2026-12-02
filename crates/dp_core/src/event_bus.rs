//! Generic publish/subscribe bus.

use std::collections::VecDeque;

type Subscriber<E> = Box<dyn FnMut(&E)>;

/// Queued events plus subscribers.
///
/// Domain code publishes without knowing who listens; presentation and audio
/// drain or flush the queue at their own pace.
pub struct EventBus<E> {
    pending: VecDeque<E>,
    subscribers: Vec<Subscriber<E>>,
}

impl<E> EventBus<E> {
    /// Creates an empty bus.
    pub fn new() -> Self {
        Self {
            pending: VecDeque::new(),
            subscribers: Vec::new(),
        }
    }

    /// Registers a handler called for every event during [`EventBus::flush`].
    pub fn subscribe(&mut self, handler: impl FnMut(&E) + 'static) {
        self.subscribers.push(Box::new(handler));
    }

    /// Queues an event.
    pub fn publish(&mut self, event: E) {
        self.pending.push_back(event);
    }

    /// Takes all pending events in publication order.
    pub fn drain(&mut self) -> impl Iterator<Item = E> + '_ {
        self.pending.drain(..)
    }

    /// Delivers pending events to every subscriber, then clears the queue.
    pub fn flush(&mut self) {
        let events: Vec<E> = self.pending.drain(..).collect();
        for event in &events {
            for subscriber in &mut self.subscribers {
                subscriber(event);
            }
        }
    }

    /// Number of pending events.
    pub fn len(&self) -> usize {
        self.pending.len()
    }

    /// Whether no events are pending.
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

impl<E> Default for EventBus<E> {
    fn default() -> Self {
        Self::new()
    }
}
