use anyhow::Result;
use gftd_core::{App, Message, Model, ElmApp, Update, View};
use gftd_pal::{Event, EventLoop, WindowEvent};
use gftd_backends::{RenderBackend, common::RenderBackend as RenderBackendTrait};
use gftd_ui::{Button, Container, Element, FlexDirection, Layout, Text, Style, Color, ListView, ListDirection};
use std::sync::{Arc, Mutex};
use gftd_core::scene::{Scene, VisualData, NodeId};
use gftd_core::renderer::RenderContext;
use std::time::Instant;

// Define our app's model
#[derive(Debug, Clone, PartialEq)]
struct CounterModel {
    count: i32,
    show_stats: bool,
    last_action: Option<String>,
    // History for undo functionality
    history: Vec<i32>,
    history_position: usize,
}

impl Model for CounterModel {
    type Message = CounterMessage;
}

// Define our app's messages
#[derive(Debug, Clone)]
enum CounterMessage {
    Increment,
    Decrement,
    Reset,
    Undo,
    Redo,
    ToggleStats,
}

impl Message for CounterMessage {}

// Our updater implementation
struct CounterUpdater;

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
            },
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
            },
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
            },
            CounterMessage::Undo => {
                if new_model.history_position > 0 {
                    new_model.history_position -= 1;
                    new_model.count = new_model.history[new_model.history_position];
                    new_model.last_action = Some("Undo".to_string());
                }
            },
            CounterMessage::Redo => {
                if new_model.history_position < new_model.history.len() {
                    new_model.history_position += 1;
                    new_model.count = new_model.history[new_model.history_position - 1];
                    new_model.last_action = Some("Redo".to_string());
                }
            },
            CounterMessage::ToggleStats => {
                new_model.show_stats = !new_model.show_stats;
                new_model.last_action = Some("Toggled Stats".to_string());
            },
        }
        
        Ok(new_model)
    }
}

// Our viewer implementation
struct CounterViewer;

impl View<CounterModel> for CounterViewer {
    fn view(&self, model: &CounterModel) -> Result<Scene> {
        let mut scene = Scene::new();
        
        // Create main container
        let main_container = create_main_container(model);
        
        // Convert Element to Scene
        element_to_scene(&main_container, scene.root, &mut scene)?;
        
        // Calculate all transforms
        scene.calculate_transforms();
        
        Ok(scene)
    }
    
    // Implement view_incremental for optimized rendering
    fn view_incremental(&self, old_model: &CounterModel, new_model: &CounterModel, old_scene: &Scene) -> Result<(Scene, std::collections::HashSet<NodeId>)> {
        // If toggling stats, changing history, or adding/removing history items, do a full re-render
        if old_model.show_stats != new_model.show_stats ||
           old_model.history.len() != new_model.history.len() || 
           old_model.history_position != new_model.history_position {
            let new_scene = self.view(new_model)?;
            let modified = new_scene.nodes.keys().cloned().collect();
            return Ok((new_scene, modified));
        }
        
        // For count changes, we can be more specific
        if old_model.count != new_model.count || old_model.last_action != new_model.last_action {
            // Clone the old scene
            let mut new_scene = old_scene.clone();
            let mut modified_nodes = std::collections::HashSet::new();
            
            // Find and update the count text node and last action node
            for (id, node) in new_scene.nodes.iter_mut() {
                if let VisualData::Text { content, .. } = &mut node.visual {
                    if content.contains("Count:") {
                        *content = format!("Count: {}", new_model.count);
                        modified_nodes.insert(*id);
                    } else if content.contains("Last action:") && new_model.last_action.is_some() {
                        *content = format!("Last action: {}", new_model.last_action.as_ref().unwrap());
                        modified_nodes.insert(*id);
                    }
                }
            }
            
            // Mark nodes as modified
            for id in &modified_nodes {
                new_scene.mark_modified(*id);
            }
            
            // Calculate transforms for modified nodes
            new_scene.calculate_transforms_incremental();
            
            return Ok((new_scene, modified_nodes));
        }
        
        // Default to full view if other properties changed
        let new_scene = self.view(new_model)?;
        let modified = new_scene.nodes.keys().cloned().collect();
        Ok((new_scene, modified))
    }
}

// Helper function to create the main container
fn create_main_container(model: &CounterModel) -> Element {
    let mut container = Container::new()
        .with_layout(Layout::new().direction(FlexDirection::Column).spacing(10.0))
        .with_style(Style::new().padding(20.0));
    
    // Add counter text
    container = container.with_child(
        Text::new(format!("Count: {}", model.count))
            .with_style(Style::new().font_size(24.0).color(Color::rgb(0.2, 0.6, 1.0)))
    );
    
    // Add button row
    container = container.with_child(
        Container::new()
            .with_layout(Layout::new().direction(FlexDirection::Row).spacing(10.0))
            .with_child(Button::new("-").on_click(CounterMessage::Decrement))
            .with_child(Button::new("Reset").on_click(CounterMessage::Reset))
            .with_child(Button::new("+").on_click(CounterMessage::Increment))
    );
    
    // Add history controls
    container = container.with_child(
        Container::new()
            .with_layout(Layout::new().direction(FlexDirection::Row).spacing(10.0))
            .with_child(Button::new("Undo").on_click(CounterMessage::Undo))
            .with_child(Button::new("Redo").on_click(CounterMessage::Redo))
    );
    
    // Add some space
    container = container.with_child(
        Container::new()
            .with_style(Style::new().height(20.0))
    );
    
    // Add history list view (only if there's history)
    if !model.history.is_empty() {
        // Create a title
        container = container.with_child(
            Text::new("History:")
                .with_style(Style::new().font_size(18.0).margin_bottom(5.0))
        );
        
        // Create history items
        let mut history_items = Vec::new();
        for (index, &value) in model.history.iter().enumerate() {
            let is_current = index == model.history_position;
            
            history_items.push(
                Container::new()
                    .with_style(Style::new()
                        .background_color(if is_current {
                            Color::rgb(0.2, 0.6, 1.0)
                        } else {
                            Color::rgb(0.9, 0.9, 0.9)
                        })
                        .padding(10.0)
                        .border_radius(5.0)
                        .width(150.0))
                    .with_child(
                        Text::new(format!("Value: {}", value))
                            .with_style(Style::new()
                                .font_size(14.0)
                                .color(if is_current {
                                    Color::rgb(1.0, 1.0, 1.0)
                                } else {
                                    Color::rgb(0.2, 0.2, 0.2)
                                }))
                    )
            );
        }
        
        // Add a list view for the history
        container = container.with_child(
            ListView::new()
                .scrollable(true)
                .with_height(150.0)
                .with_width(200.0)
                .with_item_gap(8.0)
                .with_items(history_items)
                .with_style(Style::new()
                    .background_color(Color::rgb(0.95, 0.95, 0.95))
                    .border(1.0, Color::rgb(0.8, 0.8, 0.8))
                    .border_radius(5.0)
                    .padding(10.0))
        );
    }
    
    // Add last action text
    if let Some(ref last_action) = model.last_action {
        container = container.with_child(
            Text::new(format!("Last action: {}", last_action))
                .with_style(Style::new().font_size(14.0).margin_top(10.0))
        );
    }
    
    // Toggle stats button
    container = container.with_child(
        Button::new(if model.show_stats { "Hide Stats" } else { "Show Stats" })
            .on_click(CounterMessage::ToggleStats)
            .with_style(Style::new().margin_top(20.0))
    );
    
    container.into()
}

// Helper function to convert Element to Scene
fn element_to_scene(element: &Element, parent_id: NodeId, scene: &mut Scene) -> Result<NodeId> {
    // This would be a more complete implementation in the real engine
    // For now, we'll create a simplified version for demonstration
    
    let node_id = scene.create_node();
    scene.add_child(parent_id, node_id)?;
    
    // Set node properties based on element
    if let Some(node) = scene.get_node_mut(node_id) {
        match element.tag().as_str() {
            "rect" => {
                node.visual = VisualData::Rectangle {
                    width: 100.0,
                    height: 50.0,
                    color: [0.2, 0.6, 1.0, 1.0],
                };
            },
            "text" => {
                let content = element.get_attribute("content")
                    .map(|a| a.to_string())
                    .unwrap_or_else(|| "Text".to_string());
                
                node.visual = VisualData::Text {
                    content,
                    font_size: 16.0,
                    color: [0.0, 0.0, 0.0, 1.0],
                };
            },
            _ => {}
        }
    }
    
    // Process children
    for child in element.children() {
        element_to_scene(child, node_id, scene)?;
    }
    
    Ok(node_id)
}

// UI updater for stats display
fn update_stats_ui(app: &ElmApp<CounterModel, CounterMessage, CounterUpdater, CounterViewer>, scene: &mut Scene) {
    let stats = app.render_stats();
    let model = app.model();
    
    if !model.show_stats {
        return;
    }
    
    // Find and update stats nodes
    for (_, node) in scene.nodes.iter_mut() {
        if let VisualData::Text { content, .. } = &mut node.visual {
            if content.starts_with("Render time:") {
                *content = format!("Render time: {:.2} ms", stats.render_time_ms);
                scene.mark_modified(node.id);
            } else if content.starts_with("Nodes:") {
                *content = format!("Nodes: {}", stats.node_count);
                scene.mark_modified(node.id);
            } else if content.starts_with("Draw calls:") {
                *content = format!("Draw calls: {}", stats.draw_call_count);
                scene.mark_modified(node.id);
            }
        }
    }
}

fn main() -> Result<()> {
    // Initialize logging
    #[cfg(not(target_arch = "wasm32"))]
    env_logger::init();
    
    #[cfg(target_arch = "wasm32")]
    {
        std::panic::set_hook(Box::new(console_error_panic_hook::hook));
        console_log::init_with_level(log::Level::Info).unwrap();
    }
    
    // Initialize platform abstraction layer
    gftd_pal::init()?;
    
    // Create window and event loop
    let (window, event_loop) = gftd_pal::create_window("GFTD Counter Example", 800, 600)?;
    
    // Create backend
    let mut backend = gftd_backends::create_backend()?;
    backend.init()?;
    
    // Create render target
    let target = backend.create_window_target(&window)?;
    
    // Create model
    let model = CounterModel {
        count: 0,
        show_stats: false,
        last_action: None,
        history: Vec::new(),
        history_position: 0,
    };
    
    // Create updater and viewer
    let updater = CounterUpdater;
    let viewer = CounterViewer;
    
    // Create ELM app
    let mut app = ElmApp::new(model, updater, viewer, 800, 600)?;
    
    // Performance tracking
    let mut frame_times = Vec::with_capacity(100);
    let mut last_frame_time = Instant::now();
    let mut frame_count = 0;
    let mut last_fps_update = Instant::now();
    
    // Main event loop
    event_loop.run(move |event, _, control_flow| {
        control_flow.set_poll();
        
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                control_flow.set_exit();
            },
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                if let Err(e) = backend.resize(&*target, size.width, size.height) {
                    log::error!("Failed to resize: {:?}", e);
                }
                
                if let Err(e) = app.resize(size.width, size.height) {
                    log::error!("Failed to resize app: {:?}", e);
                }
            },
            Event::WindowEvent { event: WindowEvent::KeyboardInput { input, .. }, .. } => {
                if let Some(key) = input.virtual_keycode {
                    use gftd_pal::VirtualKeyCode;
                    
                    match key {
                        VirtualKeyCode::Up | VirtualKeyCode::Plus => {
                            app.dispatch(CounterMessage::Increment);
                        },
                        VirtualKeyCode::Down | VirtualKeyCode::Minus => {
                            app.dispatch(CounterMessage::Decrement);
                        },
                        VirtualKeyCode::R => {
                            app.dispatch(CounterMessage::Reset);
                        },
                        VirtualKeyCode::Z => {
                            app.dispatch(CounterMessage::Undo);
                        },
                        VirtualKeyCode::Y => {
                            app.dispatch(CounterMessage::Redo);
                        },
                        VirtualKeyCode::S => {
                            app.dispatch(CounterMessage::ToggleStats);
                        },
                        _ => {},
                    }
                }
            },
            Event::RedrawRequested(_) => {
                // Process any pending messages
                if let Err(e) = app.process_messages() {
                    log::error!("Failed to process messages: {:?}", e);
                }
                
                // Calculate FPS and frame time
                let now = Instant::now();
                let frame_time = now.duration_since(last_frame_time).as_secs_f32() * 1000.0;
                last_frame_time = now;
                frame_times.push(frame_time);
                if frame_times.len() > 100 {
                    frame_times.remove(0);
                }
                
                frame_count += 1;
                if now.duration_since(last_fps_update).as_secs_f32() >= 1.0 {
                    let avg_frame_time = frame_times.iter().sum::<f32>() / frame_times.len() as f32;
                    let fps = frame_count as f32 / now.duration_since(last_fps_update).as_secs_f32();
                    
                    log::info!("FPS: {:.1}, Avg frame time: {:.2}ms", fps, avg_frame_time);
                    
                    frame_count = 0;
                    last_fps_update = now;
                }
                
                // Update stats in UI if needed
                if app.model().show_stats {
                    let mut scene = app.scene().clone();
                    update_stats_ui(&app, &mut scene);
                    
                    // Begin render pass
                    if let Err(e) = backend.begin_pass(&*target) {
                        log::error!("Failed to begin render pass: {:?}", e);
                        return;
                    }
                    
                    // Render the scene
                    if let Err(e) = app.render(&mut *backend) {
                        log::error!("Failed to render: {:?}", e);
                    }
                    
                    // End render pass
                    if let Err(e) = backend.end_pass() {
                        log::error!("Failed to end render pass: {:?}", e);
                    }
                    
                    // Flush commands to GPU
                    if let Err(e) = backend.flush() {
                        log::error!("Failed to flush: {:?}", e);
                    }
                } else {
                    // Begin render pass
                    if let Err(e) = backend.begin_pass(&*target) {
                        log::error!("Failed to begin render pass: {:?}", e);
                        return;
                    }
                    
                    // Render the scene
                    if let Err(e) = app.render(&mut *backend) {
                        log::error!("Failed to render: {:?}", e);
                    }
                    
                    // End render pass
                    if let Err(e) = backend.end_pass() {
                        log::error!("Failed to end render pass: {:?}", e);
                    }
                    
                    // Flush commands to GPU
                    if let Err(e) = backend.flush() {
                        log::error!("Failed to flush: {:?}", e);
                    }
                }
                
                window.request_redraw();
            },
            Event::MainEventsCleared => {
                window.request_redraw();
            },
            _ => (),
        }
    });
} 