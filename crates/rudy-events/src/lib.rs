//! Small in-process event fan-out for desktop shell coordination.

use rudy_core::ProductId;
use std::sync::mpsc::{self, Receiver, Sender};

/// Events shared between the desktop shell and product workspaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppEvent {
    /// The user opened a product.
    ProductOpened(ProductId),
    /// The user changed the global appearance preference.
    ThemeChanged,
}

/// Publisher and subscription factory for application events.
#[derive(Default)]
pub struct EventBus {
    subscribers: Vec<Sender<AppEvent>>,
}

impl EventBus {
    /// Creates an empty event bus.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a receiver for future published events.
    pub fn subscribe(&mut self) -> Receiver<AppEvent> {
        let (sender, receiver) = mpsc::channel();
        self.subscribers.push(sender);
        receiver
    }

    /// Publishes an event to active subscribers and removes disconnected receivers.
    pub fn publish(&mut self, event: AppEvent) {
        self.subscribers
            .retain(|subscriber| subscriber.send(event.clone()).is_ok());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishes_to_subscribers_and_prunes_closed_receivers() {
        let mut bus = EventBus::new();
        let receiver = bus.subscribe();
        let closed = bus.subscribe();
        drop(closed);

        bus.publish(AppEvent::ThemeChanged);

        assert_eq!(receiver.recv().unwrap(), AppEvent::ThemeChanged);
        assert_eq!(bus.subscribers.len(), 1);
    }
}
