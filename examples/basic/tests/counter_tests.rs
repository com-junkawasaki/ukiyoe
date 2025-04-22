use anyhow::Result;
use hokusai_core::{Message, Model, Update};

// Import the model and updater from the main code
use hokusai_basic_example::{CounterMessage, CounterModel, CounterUpdater};

#[test]
fn test_increment() -> Result<()> {
    // Create initial model
    let model = CounterModel {
        count: 0,
        show_stats: false,
        last_action: None,
        history: Vec::new(),
        history_position: 0,
    };

    // Create updater
    let updater = CounterUpdater;

    // Test increment
    let new_model = updater.update(&model, &CounterMessage::Increment)?;
    
    // Verify 
    assert_eq!(new_model.count, 1);
    assert_eq!(new_model.history.len(), 1);
    assert_eq!(new_model.history[0], 0); // Previous value stored in history
    assert_eq!(new_model.history_position, 1);
    assert_eq!(new_model.last_action, Some("Incremented".to_string()));

    Ok(())
}

#[test]
fn test_decrement() -> Result<()> {
    // Create initial model
    let model = CounterModel {
        count: 0,
        show_stats: false,
        last_action: None,
        history: Vec::new(),
        history_position: 0,
    };

    // Create updater
    let updater = CounterUpdater;

    // Test decrement
    let new_model = updater.update(&model, &CounterMessage::Decrement)?;
    
    // Verify 
    assert_eq!(new_model.count, -1);
    assert_eq!(new_model.history.len(), 1);
    assert_eq!(new_model.history[0], 0); // Previous value stored in history
    assert_eq!(new_model.history_position, 1);
    assert_eq!(new_model.last_action, Some("Decremented".to_string()));

    Ok(())
}

#[test]
fn test_reset() -> Result<()> {
    // Create initial model with non-zero count
    let model = CounterModel {
        count: 5,
        show_stats: false,
        last_action: None,
        history: Vec::new(),
        history_position: 0,
    };

    // Create updater
    let updater = CounterUpdater;

    // Test reset
    let new_model = updater.update(&model, &CounterMessage::Reset)?;
    
    // Verify 
    assert_eq!(new_model.count, 0);
    assert_eq!(new_model.history.len(), 1);
    assert_eq!(new_model.history[0], 5); // Previous value stored in history
    assert_eq!(new_model.history_position, 1);
    assert_eq!(new_model.last_action, Some("Reset".to_string()));

    Ok(())
}

#[test]
fn test_reset_when_already_zero() -> Result<()> {
    // Create initial model with zero count
    let model = CounterModel {
        count: 0,
        show_stats: false,
        last_action: None,
        history: Vec::new(),
        history_position: 0,
    };

    // Create updater
    let updater = CounterUpdater;

    // Test reset when already zero
    let new_model = updater.update(&model, &CounterMessage::Reset)?;
    
    // Verify (should be the same as initial model, no history added)
    assert_eq!(new_model.count, 0);
    assert_eq!(new_model.history.len(), 0);
    assert_eq!(new_model.history_position, 0);
    assert_eq!(new_model.last_action, None);

    Ok(())
}

#[test]
fn test_undo_redo() -> Result<()> {
    // Create updater
    let updater = CounterUpdater;

    // Create initial model
    let mut model = CounterModel {
        count: 0,
        show_stats: false,
        last_action: None,
        history: Vec::new(),
        history_position: 0,
    };

    // Perform some actions
    model = updater.update(&model, &CounterMessage::Increment)?; // count = 1
    model = updater.update(&model, &CounterMessage::Increment)?; // count = 2
    model = updater.update(&model, &CounterMessage::Increment)?; // count = 3
    
    // Verify history
    assert_eq!(model.count, 3);
    assert_eq!(model.history.len(), 3);
    assert_eq!(model.history_position, 3);
    
    // Test undo (count should go back to 2)
    let model_after_undo = updater.update(&model, &CounterMessage::Undo)?;
    assert_eq!(model_after_undo.count, 2);
    assert_eq!(model_after_undo.history_position, 2);
    assert_eq!(model_after_undo.last_action, Some("Undo".to_string()));
    
    // Test another undo (count should go back to 1)
    let model_after_undo2 = updater.update(&model_after_undo, &CounterMessage::Undo)?;
    assert_eq!(model_after_undo2.count, 1);
    assert_eq!(model_after_undo2.history_position, 1);
    
    // Test redo (count should go to 2 again)
    let model_after_redo = updater.update(&model_after_undo2, &CounterMessage::Redo)?;
    assert_eq!(model_after_redo.count, 2);
    assert_eq!(model_after_redo.history_position, 2);
    assert_eq!(model_after_redo.last_action, Some("Redo".to_string()));
    
    // Test redo again (count should go to 3 again)
    let model_after_redo2 = updater.update(&model_after_redo, &CounterMessage::Redo)?;
    assert_eq!(model_after_redo2.count, 3);
    assert_eq!(model_after_redo2.history_position, 3);
    
    Ok(())
}

#[test]
fn test_toggle_stats() -> Result<()> {
    // Create initial model with stats not showing
    let model = CounterModel {
        count: 0,
        show_stats: false,
        last_action: None,
        history: Vec::new(),
        history_position: 0,
    };

    // Create updater
    let updater = CounterUpdater;

    // Test toggling stats on
    let model_with_stats = updater.update(&model, &CounterMessage::ToggleStats)?;
    assert_eq!(model_with_stats.show_stats, true);
    assert_eq!(model_with_stats.last_action, Some("Toggled Stats".to_string()));
    
    // Test toggling stats off again
    let model_without_stats = updater.update(&model_with_stats, &CounterMessage::ToggleStats)?;
    assert_eq!(model_without_stats.show_stats, false);
    
    Ok(())
}

#[test]
fn test_history_truncation_on_new_action() -> Result<()> {
    // Create updater
    let updater = CounterUpdater;

    // Create initial model
    let mut model = CounterModel {
        count: 0,
        show_stats: false,
        last_action: None,
        history: Vec::new(),
        history_position: 0,
    };

    // Add several actions
    model = updater.update(&model, &CounterMessage::Increment)?; // count = 1
    model = updater.update(&model, &CounterMessage::Increment)?; // count = 2
    model = updater.update(&model, &CounterMessage::Increment)?; // count = 3
    
    // Undo twice
    model = updater.update(&model, &CounterMessage::Undo)?; // count = 2
    model = updater.update(&model, &CounterMessage::Undo)?; // count = 1
    
    // At this point:
    // - history = [0, 1, 2]
    // - history_position = 1
    // - count = 1
    assert_eq!(model.count, 1);
    assert_eq!(model.history.len(), 3);
    assert_eq!(model.history_position, 1);
    
    // Now do a new action - this should truncate the history
    model = updater.update(&model, &CounterMessage::Increment)?; // count = 2
    
    // History should now be [0, 1] (truncated) plus the new state before increment
    // - history = [0, 1, 1]
    // - history_position = 3
    // - count = 2
    assert_eq!(model.count, 2);
    assert_eq!(model.history.len(), 3);
    assert_eq!(model.history_position, 3);
    assert_eq!(model.history[0], 0);
    assert_eq!(model.history[1], 1);
    assert_eq!(model.history[2], 1);
    
    Ok(())
} 