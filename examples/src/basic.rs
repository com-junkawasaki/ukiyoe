use hokusai_core::types::Engine;
use log::{info, LevelFilter};
use std::sync::Once;

static INIT: Once = Once::new();

fn setup_logger() {
    INIT.call_once(|| {
        env_logger::builder()
            .filter_level(LevelFilter::Info)
            .init();
    });
}

async fn run() {
    // Initialize logger
    setup_logger();
    
    info!("Creating a new engine instance");
    let mut engine = Engine::new();
    
    info!("Engine state: {}", engine.state_machine.state());
    assert!(engine.state_machine.is_uninitialized());
    
    info!("Configuring engine");
    engine.configure().await.unwrap();
    
    info!("Engine state: {}", engine.state_machine.state());
    assert!(engine.state_machine.is_configured());
    
    info!("Starting engine");
    engine.start().unwrap();
    
    info!("Engine state: {}", engine.state_machine.state());
    assert!(engine.state_machine.is_running());
    
    info!("Rendering frame");
    engine.render_frame(0).unwrap();
    
    info!("Engine state: {}", engine.state_machine.state());
    assert!(engine.state_machine.is_running());
    
    info!("Stopping engine");
    engine.state_machine.stop().unwrap();
    
    info!("Engine state: {}", engine.state_machine.state());
    assert!(engine.state_machine.is_configured());
    
    info!("Engine test completed successfully!");
}

fn main() {
    // Run the async main function
    pollster::block_on(run());
} 