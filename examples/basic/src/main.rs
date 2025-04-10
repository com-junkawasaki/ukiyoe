#[cfg(feature = "ui")]
use anyhow::Result;
#[cfg(feature = "ui")]
use gftd_backends::{common::RenderBackend as RenderBackendTrait, RenderBackend};
#[cfg(feature = "ui")]
use gftd_core::renderer::RenderContext;
#[cfg(feature = "ui")]
use gftd_core::scene::{NodeId, Scene, VisualData};
#[cfg(feature = "ui")]
use gftd_core::{App, ElmApp, Message, Model, Update, View};
#[cfg(feature = "ui")]
use gftd_pal::{Event, EventLoop, WindowEvent};
#[cfg(feature = "ui")]
use gftd_ui::{
    AlignItems, Button, Color, Container, Element, FlexDirection, JustifyContent, Layout,
    ListDirection, ListView, Style, Text,
};

// Import the model and updater from our lib.rs
#[cfg(feature = "ui")]
use gftd_basic_example::{CounterMessage, CounterModel, CounterUpdater};

#[cfg(feature = "ui")]
use std::sync::{Arc, Mutex};
#[cfg(feature = "ui")]
use std::time::Instant;

// Our viewer implementation
#[cfg(feature = "ui")]
struct CounterViewer;

#[cfg(feature = "ui")]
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
    fn view_incremental(
        &self,
        old_model: &CounterModel,
        new_model: &CounterModel,
        old_scene: &Scene,
    ) -> Result<(Scene, std::collections::HashSet<NodeId>)> {
        // If toggling stats, changing history, or adding/removing history items, do a full re-render
        if old_model.show_stats != new_model.show_stats
            || old_model.history.len() != new_model.history.len()
            || old_model.history_position != new_model.history_position
        {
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
                        *content =
                            format!("Last action: {}", new_model.last_action.as_ref().unwrap());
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
#[cfg(feature = "ui")]
fn create_main_container(model: &CounterModel) -> Element {
    let mut container = Container::new()
        .with_layout(Layout::new().direction(FlexDirection::Column).spacing(10.0))
        .with_style(Style::new().padding(20.0));

    // Add counter text
    container = container.with_child(
        Text::new(format!("Count: {}", model.count)).with_style(
            Style::new()
                .font_size(24.0)
                .color(Color::rgb(0.2, 0.6, 1.0)),
        ),
    );

    // Add button row
    container = container.with_child(
        Container::new()
            .with_layout(
                Layout::new()
                    .direction(FlexDirection::Row)
                    .justify_content(JustifyContent::SpaceEvenly)
                    .gap(10.0),
            )
            .with_child(Button::new("-").on_click(CounterMessage::Decrement))
            .with_child(Button::new("Reset").on_click(CounterMessage::Reset))
            .with_child(Button::new("+").on_click(CounterMessage::Increment)),
    );

    // Add history controls
    container = container.with_child(
        Container::new()
            .with_layout(Layout::new().direction(FlexDirection::Row).spacing(10.0))
            .with_child(Button::new("Undo").on_click(CounterMessage::Undo))
            .with_child(Button::new("Redo").on_click(CounterMessage::Redo)),
    );

    // Add some space
    container = container.with_child(Container::new().with_style(Style::new().height(20.0)));

    // Add history list view (only if there's history)
    if !model.history.is_empty() {
        // Create a title
        container = container.with_child(
            Text::new("History:").with_style(Style::new().font_size(18.0).margin_bottom(5.0)),
        );

        // Create history items
        let mut history_items = Vec::new();
        for (index, &value) in model.history.iter().enumerate() {
            let is_current = index == model.history_position;

            history_items.push(
                Container::new()
                    .with_style(
                        Style::new()
                            .background_color(if is_current {
                                Color::rgb(0.2, 0.6, 1.0)
                            } else {
                                Color::rgb(0.9, 0.9, 0.9)
                            })
                            .padding(10.0)
                            .border_radius(5.0)
                            .width(150.0),
                    )
                    .with_child(Text::new(format!("Value: {}", value)).with_style(
                        Style::new().font_size(14.0).color(if is_current {
                            Color::rgb(1.0, 1.0, 1.0)
                        } else {
                            Color::rgb(0.2, 0.2, 0.2)
                        }),
                    )),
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
                .with_style(
                    Style::new()
                        .background_color(Color::rgb(0.95, 0.95, 0.95))
                        .border(1.0, Color::rgb(0.8, 0.8, 0.8))
                        .border_radius(5.0)
                        .padding(10.0),
                ),
        );
    }

    // Add last action text
    if let Some(ref last_action) = model.last_action {
        container = container.with_child(
            Text::new(format!("Last action: {}", last_action))
                .with_style(Style::new().font_size(14.0).margin_top(10.0)),
        );
    }

    // Toggle stats button
    container = container.with_child(
        Button::new(if model.show_stats {
            "Hide Stats"
        } else {
            "Show Stats"
        })
        .on_click(CounterMessage::ToggleStats)
        .with_style(Style::new().margin_top(20.0)),
    );

    container.into()
}

// Helper function to convert Element to Scene
#[cfg(feature = "ui")]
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
            }
            "text" => {
                let content = element
                    .get_attribute("content")
                    .map(|a| a.to_string())
                    .unwrap_or_else(|| "Text".to_string());

                node.visual = VisualData::Text {
                    content,
                    font_size: 16.0,
                    color: [0.0, 0.0, 0.0, 1.0],
                };
            }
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
#[cfg(feature = "ui")]
fn update_stats_ui(
    app: &ElmApp<CounterModel, CounterMessage, CounterUpdater, CounterViewer>,
    scene: &mut Scene,
) {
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

#[cfg(feature = "ui")]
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

    // Create viewer and updater
    let viewer = CounterViewer;
    let updater = CounterUpdater;

    // Create app
    let app = Arc::new(Mutex::new(ElmApp::new(model, updater, viewer)));

    // Initial render
    let app_clone = app.clone();
    let mut scene = app_clone.lock().unwrap().render()?;

    // Add stats UI elements if needed
    if app_clone.lock().unwrap().model().show_stats {
        // Add stats as text nodes
        let parent_id = scene.root;
        let stats_node = scene.create_node();
        scene.add_child(parent_id, stats_node)?;

        if let Some(node) = scene.get_node_mut(stats_node) {
            node.visual = VisualData::Text {
                content: "Render time: 0.00 ms".to_string(),
                font_size: 12.0,
                color: [0.7, 0.7, 0.7, 1.0],
            };
            node.x = 10.0;
            node.y = 10.0;
        }

        let nodes_node = scene.create_node();
        scene.add_child(parent_id, nodes_node)?;

        if let Some(node) = scene.get_node_mut(nodes_node) {
            node.visual = VisualData::Text {
                content: "Nodes: 0".to_string(),
                font_size: 12.0,
                color: [0.7, 0.7, 0.7, 1.0],
            };
            node.x = 10.0;
            node.y = 30.0;
        }

        let draw_calls_node = scene.create_node();
        scene.add_child(parent_id, draw_calls_node)?;

        if let Some(node) = scene.get_node_mut(draw_calls_node) {
            node.visual = VisualData::Text {
                content: "Draw calls: 0".to_string(),
                font_size: 12.0,
                color: [0.7, 0.7, 0.7, 1.0],
            };
            node.x = 10.0;
            node.y = 50.0;
        }
    }

    // Create render context
    let mut render_ctx = RenderContext::new();
    backend.prepare_frame(&target)?;
    backend.render_scene(&scene, &mut render_ctx)?;
    backend.present_frame(&target)?;

    // Main event loop
    let app_clone = app.clone();
    event_loop.run(move |event, _, control_flow| {
        control_flow.set_poll();

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                control_flow.set_exit();
            }
            Event::WindowEvent {
                event: WindowEvent::KeyboardInput { input, .. },
                ..
            } => {
                if let Some(key_code) = input.virtual_keycode {
                    match key_code {
                        gftd_pal::VirtualKeyCode::Up => {
                            let mut app = app_clone.lock().unwrap();
                            let _ = app.dispatch(&CounterMessage::Increment);
                        }
                        gftd_pal::VirtualKeyCode::Down => {
                            let mut app = app_clone.lock().unwrap();
                            let _ = app.dispatch(&CounterMessage::Decrement);
                        }
                        gftd_pal::VirtualKeyCode::R => {
                            let mut app = app_clone.lock().unwrap();
                            let _ = app.dispatch(&CounterMessage::Reset);
                        }
                        gftd_pal::VirtualKeyCode::Z => {
                            let mut app = app_clone.lock().unwrap();
                            let _ = app.dispatch(&CounterMessage::Undo);
                        }
                        gftd_pal::VirtualKeyCode::Y => {
                            let mut app = app_clone.lock().unwrap();
                            let _ = app.dispatch(&CounterMessage::Redo);
                        }
                        gftd_pal::VirtualKeyCode::S => {
                            let mut app = app_clone.lock().unwrap();
                            let _ = app.dispatch(&CounterMessage::ToggleStats);
                        }
                        _ => {}
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::MouseInput { state, button, .. },
                ..
            } => {
                if state == gftd_pal::ElementState::Released
                    && button == gftd_pal::MouseButton::Left
                {
                    // Handle mouse clicks (would check against scene nodes in a real app)
                }
            }
            Event::MainEventsCleared => {
                // Check if we need to update our rendering
                let needs_render = {
                    let mut app = app_clone.lock().unwrap();
                    app.needs_render()
                };

                if needs_render {
                    let mut app = app_clone.lock().unwrap();
                    match app.render_incremental(&scene) {
                        Ok((new_scene, _modified)) => {
                            scene = new_scene;
                            update_stats_ui(&app, &mut scene);
                            backend.prepare_frame(&target).unwrap();
                            backend.render_scene(&scene, &mut render_ctx).unwrap();
                            backend.present_frame(&target).unwrap();
                        }
                        Err(e) => {
                            eprintln!("Render error: {}", e);
                        }
                    }
                }
            }
            _ => {}
        }
    })
}

#[cfg(not(feature = "ui"))]
fn main() {
    println!("Run with the 'ui' feature to see the application.");
}
