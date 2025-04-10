use anyhow::Result;
use gftd_core::{Message, Model, Update};
use std::time::Instant;

// Re-export the main types for tests
#[cfg(feature = "ui")]
pub use gftd_ui;

// Define our app's model
#[derive(Debug, Clone, PartialEq)]
pub struct CounterModel {
    pub count: i32,
    pub show_stats: bool,
    pub last_action: Option<String>,
    // History for undo functionality
    pub history: Vec<i32>,
    pub history_position: usize,
}

impl Model for CounterModel {
    type Message = CounterMessage;
}

// Define our app's messages
#[derive(Debug, Clone)]
pub enum CounterMessage {
    Increment,
    Decrement,
    Reset,
    Undo,
    Redo,
    ToggleStats,
}

impl Message for CounterMessage {}

// Our updater implementation
pub struct CounterUpdater;

impl Update<CounterModel, CounterMessage> for CounterUpdater {
    fn update(&self, model: &CounterModel, message: &CounterMessage) -> Result<CounterModel> {
        let mut new_model = model.clone();

        match message {
            CounterMessage::Increment => {
                // Save current state to history
                if new_model.history_position < new_model.history.len() {
                    // Truncate history if we're not at the end
                    new_model.history.truncate(new_model.history_position);
                }
                new_model.history.push(new_model.count);
                new_model.history_position = new_model.history.len();

                // Update count
                new_model.count += 1;
                new_model.last_action = Some("Incremented".to_string());
            }
            CounterMessage::Decrement => {
                // Save current state to history
                if new_model.history_position < new_model.history.len() {
                    // Truncate history if we're not at the end
                    new_model.history.truncate(new_model.history_position);
                }
                new_model.history.push(new_model.count);
                new_model.history_position = new_model.history.len();

                // Update count
                new_model.count -= 1;
                new_model.last_action = Some("Decremented".to_string());
            }
            CounterMessage::Reset => {
                // Save current state to history
                if new_model.count != 0 {
                    if new_model.history_position < new_model.history.len() {
                        // Truncate history if we're not at the end
                        new_model.history.truncate(new_model.history_position);
                    }
                    new_model.history.push(new_model.count);
                    new_model.history_position = new_model.history.len();

                    // Reset count
                    new_model.count = 0;
                    new_model.last_action = Some("Reset".to_string());
                }
            }
            CounterMessage::Undo => {
                if new_model.history_position > 0 {
                    new_model.history_position -= 1;
                    new_model.count = new_model.history[new_model.history_position];
                    new_model.last_action = Some("Undo".to_string());
                }
            }
            CounterMessage::Redo => {
                if new_model.history_position < new_model.history.len() {
                    new_model.history_position += 1;
                    new_model.count = new_model.history[new_model.history_position - 1];
                    new_model.last_action = Some("Redo".to_string());
                }
            }
            CounterMessage::ToggleStats => {
                new_model.show_stats = !new_model.show_stats;
                new_model.last_action = Some("Toggled Stats".to_string());
            }
        }

        Ok(new_model)
    }
} 