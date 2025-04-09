use anyhow::Result;
use gftd_backends::{
    common::{
        AddressMode, FilterMode, ImageData, RenderBackend as RenderBackendTrait, RenderCommand,
        SamplerDescriptor, TextureDescriptor, TextureFormat, TextureUsage,
    },
    RenderBackend,
};
use gftd_core::scene::{NodeId, Scene, VisualData};
use gftd_core::{ElmApp, Message, Model, Update, View};
use gftd_pal::{Event, EventLoop, VirtualKeyCode, WindowEvent};
use gftd_ui::{Color, Container, Element, FlexDirection, Layout, Style, Text};
use std::path::Path;
use std::time::Instant;

// Define our app's model
#[derive(Debug, Clone, PartialEq)]
struct TextureViewModel {
    rotation: f32,
    scale: f32,
    show_stats: bool,
    filter_mode: FilterMode,
    address_mode: AddressMode,
}

impl Model for TextureViewModel {
    type Message = TextureViewMessage;
}

// Define our app's messages
#[derive(Debug, Clone)]
enum TextureViewMessage {
    Rotate(f32),
    Scale(f32),
    ToggleStats,
    ChangeFilterMode,
    ChangeAddressMode,
}

impl Message for TextureViewMessage {}

// Our updater implementation
struct TextureViewUpdater;

impl Update<TextureViewModel, TextureViewMessage> for TextureViewUpdater {
    fn update(
        &self,
        model: &TextureViewModel,
        message: &TextureViewMessage,
    ) -> Result<TextureViewModel> {
        let mut new_model = model.clone();

        match message {
            TextureViewMessage::Rotate(angle) => {
                new_model.rotation += angle;
                // Normalize rotation to 0-360 degrees
                while new_model.rotation >= 360.0 {
                    new_model.rotation -= 360.0;
                }
                while new_model.rotation < 0.0 {
                    new_model.rotation += 360.0;
                }
            }
            TextureViewMessage::Scale(factor) => {
                new_model.scale *= factor;
                // Clamp scale between 0.1 and 5.0
                new_model.scale = new_model.scale.max(0.1).min(5.0);
            }
            TextureViewMessage::ToggleStats => {
                new_model.show_stats = !new_model.show_stats;
            }
            TextureViewMessage::ChangeFilterMode => {
                new_model.filter_mode = match new_model.filter_mode {
                    FilterMode::Nearest => FilterMode::Linear,
                    FilterMode::Linear => FilterMode::Nearest,
                };
            }
            TextureViewMessage::ChangeAddressMode => {
                new_model.address_mode = match new_model.address_mode {
                    AddressMode::ClampToEdge => AddressMode::Repeat,
                    AddressMode::Repeat => AddressMode::MirrorRepeat,
                    AddressMode::MirrorRepeat => AddressMode::ClampToEdge,
                };
            }
        }

        Ok(new_model)
    }
}

// Our viewer implementation
struct TextureViewer {
    texture_id: u64,
    sampler_id: u64,
}

impl TextureViewer {
    fn new(texture_id: u64, sampler_id: u64) -> Self {
        Self {
            texture_id,
            sampler_id,
        }
    }
}

impl View<TextureViewModel> for TextureViewer {
    fn view(&self, model: &TextureViewModel) -> Result<Scene> {
        let mut scene = Scene::new();

        // Create a textured quad in the center of the screen
        let node_id = scene.create_node();
        scene.add_child(scene.root, node_id)?;

        if let Some(node) = scene.get_node_mut(node_id) {
            // Set up a rectangle with a texture
            node.visual = VisualData::Rectangle {
                width: 256.0 * model.scale,
                height: 256.0 * model.scale,
                color: [1.0, 1.0, 1.0, 1.0],
            };

            // Apply rotation
            node.rotation = model.rotation * std::f32::consts::PI / 180.0;
        }

        // Add UI elements
        let ui_node_id = scene.create_node();
        scene.add_child(scene.root, ui_node_id)?;

        if let Some(node) = scene.get_node_mut(ui_node_id) {
            node.position = glam::Vec2::new(10.0, 10.0);
        }

        // Create UI container
        let ui_container = create_ui_container(model);

        // Convert Element to Scene
        element_to_scene(&ui_container, ui_node_id, &mut scene)?;

        // Calculate all transforms
        scene.calculate_transforms();

        Ok(scene)
    }
}

// Helper function to create the UI container
fn create_ui_container(model: &TextureViewModel) -> Element {
    let mut container = Container::new()
        .with_layout(Layout::new().direction(FlexDirection::Column).spacing(5.0))
        .with_style(
            Style::new()
                .padding(10.0)
                .background(Color::rgba(0.1, 0.1, 0.1, 0.7)),
        );

    // Add controls info
    container = container.with_child(
        Text::new("Texture Example").with_style(
            Style::new()
                .font_size(20.0)
                .color(Color::rgb(1.0, 1.0, 1.0)),
        ),
    );

    container = container.with_child(
        Text::new(format!("Rotation: {:.1}°", model.rotation)).with_style(
            Style::new()
                .font_size(16.0)
                .color(Color::rgb(0.8, 0.8, 0.8)),
        ),
    );

    container = container.with_child(
        Text::new(format!("Scale: {:.2}x", model.scale)).with_style(
            Style::new()
                .font_size(16.0)
                .color(Color::rgb(0.8, 0.8, 0.8)),
        ),
    );

    let filter_mode_text = match model.filter_mode {
        FilterMode::Nearest => "Nearest",
        FilterMode::Linear => "Linear",
    };

    container = container.with_child(
        Text::new(format!("Filter Mode: {}", filter_mode_text)).with_style(
            Style::new()
                .font_size(16.0)
                .color(Color::rgb(0.8, 0.8, 0.8)),
        ),
    );

    let address_mode_text = match model.address_mode {
        AddressMode::ClampToEdge => "Clamp to Edge",
        AddressMode::Repeat => "Repeat",
        AddressMode::MirrorRepeat => "Mirror Repeat",
    };

    container = container.with_child(
        Text::new(format!("Address Mode: {}", address_mode_text)).with_style(
            Style::new()
                .font_size(16.0)
                .color(Color::rgb(0.8, 0.8, 0.8)),
        ),
    );

    // Add controls help
    container = container.with_child(
        Text::new("Controls:").with_style(
            Style::new()
                .font_size(16.0)
                .color(Color::rgb(0.8, 0.8, 0.8)),
        ),
    );

    container = container.with_child(
        Text::new("Left/Right: Rotate").with_style(
            Style::new()
                .font_size(14.0)
                .color(Color::rgb(0.7, 0.7, 0.7)),
        ),
    );

    container = container.with_child(
        Text::new("Up/Down: Scale").with_style(
            Style::new()
                .font_size(14.0)
                .color(Color::rgb(0.7, 0.7, 0.7)),
        ),
    );

    container = container.with_child(
        Text::new("F: Toggle Filter Mode").with_style(
            Style::new()
                .font_size(14.0)
                .color(Color::rgb(0.7, 0.7, 0.7)),
        ),
    );

    container = container.with_child(
        Text::new("A: Toggle Address Mode").with_style(
            Style::new()
                .font_size(14.0)
                .color(Color::rgb(0.7, 0.7, 0.7)),
        ),
    );

    container = container.with_child(
        Text::new("S: Toggle Stats").with_style(
            Style::new()
                .font_size(14.0)
                .color(Color::rgb(0.7, 0.7, 0.7)),
        ),
    );

    // Show stats if enabled
    if model.show_stats {
        container = container.with_child(
            Container::new()
                .with_layout(Layout::new().direction(FlexDirection::Column).spacing(5.0))
                .with_style(
                    Style::new()
                        .padding(10.0)
                        .background(Color::rgba(0.2, 0.2, 0.2, 0.5)),
                )
                .with_child(
                    Text::new("Performance Stats")
                        .with_style(Style::new().font_size(16.0).font_weight("bold")),
                )
                .with_child(Text::new("Render time: - ms").with_style(Style::new().font_size(14.0)))
                .with_child(Text::new("Draw calls: -").with_style(Style::new().font_size(14.0)))
                .with_child(Text::new("FPS: -").with_style(Style::new().font_size(14.0))),
        );
    }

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
            }
            "text" => {
                let content = element
                    .get_attribute("content")
                    .map(|a| a.to_string())
                    .unwrap_or_else(|| "Text".to_string());

                node.visual = VisualData::Text {
                    content,
                    font_size: 16.0,
                    color: [1.0, 1.0, 1.0, 1.0],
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
    let (window, event_loop) = gftd_pal::create_window("GFTD Texture Example", 800, 600)?;

    // Create backend
    let mut backend = gftd_backends::create_backend()?;
    backend.init()?;

    // Create render target
    let target = backend.create_window_target(&window)?;

    // Load texture
    let asset_path = Path::new("examples/texture/assets/logo.png");
    let texture_id = if asset_path.exists() {
        backend.create_texture_from_path(asset_path.to_str().unwrap())?
    } else {
        // Create a simple checkboard pattern if the image doesn't exist
        let width = 256;
        let height = 256;
        let mut data = Vec::with_capacity(width * height * 4);

        for y in 0..height {
            for x in 0..width {
                let cell_size = 32;
                let is_white = ((x / cell_size) + (y / cell_size)) % 2 == 0;

                if is_white {
                    // White
                    data.push(255);
                    data.push(255);
                    data.push(255);
                    data.push(255);
                } else {
                    // Gray
                    data.push(128);
                    data.push(128);
                    data.push(128);
                    data.push(255);
                }
            }
        }

        let descriptor = TextureDescriptor {
            width: width as u32,
            height: height as u32,
            depth: 1,
            format: TextureFormat::RGBA8Unorm,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsage::SHADER_READ | TextureUsage::COPY_DST,
            label: Some("Checkerboard".to_string()),
        };

        backend.create_texture(&descriptor, Some(ImageData::Vec(data)))?
    };

    // Create default sampler
    let sampler_descriptor = SamplerDescriptor {
        min_filter: FilterMode::Linear,
        mag_filter: FilterMode::Linear,
        mipmap_filter: FilterMode::Linear,
        address_mode_u: AddressMode::ClampToEdge,
        address_mode_v: AddressMode::ClampToEdge,
        address_mode_w: AddressMode::ClampToEdge,
        max_anisotropy: 1,
    };

    let sampler_id = backend.create_sampler(&sampler_descriptor)?;

    // Create model
    let model = TextureViewModel {
        rotation: 0.0,
        scale: 1.0,
        show_stats: false,
        filter_mode: FilterMode::Linear,
        address_mode: AddressMode::ClampToEdge,
    };

    // Create updater and viewer
    let updater = TextureViewUpdater;
    let viewer = TextureViewer::new(texture_id, sampler_id);

    // Create ELM app
    let mut app = ElmApp::new(model, updater, viewer, 800, 600)?;

    // Performance tracking
    let mut frame_times = Vec::with_capacity(100);
    let mut last_frame_time = Instant::now();
    let mut frame_count = 0;
    let mut last_fps_update = Instant::now();
    let mut fps = 0.0;

    // Main event loop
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
                event: WindowEvent::Resized(size),
                ..
            } => {
                if let Err(e) = backend.resize(&*target, size.width, size.height) {
                    log::error!("Failed to resize: {:?}", e);
                }

                if let Err(e) = app.resize(size.width, size.height) {
                    log::error!("Failed to resize app: {:?}", e);
                }
            }
            Event::WindowEvent {
                event: WindowEvent::KeyboardInput { input, .. },
                ..
            } => {
                if let Some(key) = input.virtual_keycode {
                    match key {
                        VirtualKeyCode::Left => {
                            app.dispatch(TextureViewMessage::Rotate(-5.0));
                        }
                        VirtualKeyCode::Right => {
                            app.dispatch(TextureViewMessage::Rotate(5.0));
                        }
                        VirtualKeyCode::Up => {
                            app.dispatch(TextureViewMessage::Scale(1.1));
                        }
                        VirtualKeyCode::Down => {
                            app.dispatch(TextureViewMessage::Scale(0.9));
                        }
                        VirtualKeyCode::S => {
                            app.dispatch(TextureViewMessage::ToggleStats);
                        }
                        VirtualKeyCode::F => {
                            app.dispatch(TextureViewMessage::ChangeFilterMode);

                            // Update sampler with new filter mode
                            if let Err(e) = backend.destroy_sampler(sampler_id) {
                                log::error!("Failed to destroy sampler: {:?}", e);
                            }

                            // Get current model values
                            let model = app.model();

                            let new_sampler_descriptor = SamplerDescriptor {
                                min_filter: model.filter_mode,
                                mag_filter: model.filter_mode,
                                mipmap_filter: model.filter_mode,
                                address_mode_u: model.address_mode,
                                address_mode_v: model.address_mode,
                                address_mode_w: model.address_mode,
                                max_anisotropy: 1,
                            };

                            match backend.create_sampler(&new_sampler_descriptor) {
                                Ok(new_id) => {
                                    // We can't update the viewer here, but we can use the sampler
                                    // through the backend command system
                                    if let Err(e) =
                                        backend.submit_command(RenderCommand::BindTexture {
                                            texture_id,
                                            slot: 0,
                                        })
                                    {
                                        log::error!("Failed to bind texture: {:?}", e);
                                    }
                                }
                                Err(e) => {
                                    log::error!("Failed to create sampler: {:?}", e);
                                }
                            }
                        }
                        VirtualKeyCode::A => {
                            app.dispatch(TextureViewMessage::ChangeAddressMode);

                            // Update sampler with new address mode
                            if let Err(e) = backend.destroy_sampler(sampler_id) {
                                log::error!("Failed to destroy sampler: {:?}", e);
                            }

                            // Get current model values
                            let model = app.model();

                            let new_sampler_descriptor = SamplerDescriptor {
                                min_filter: model.filter_mode,
                                mag_filter: model.filter_mode,
                                mipmap_filter: model.filter_mode,
                                address_mode_u: model.address_mode,
                                address_mode_v: model.address_mode,
                                address_mode_w: model.address_mode,
                                max_anisotropy: 1,
                            };

                            match backend.create_sampler(&new_sampler_descriptor) {
                                Ok(new_id) => {
                                    // We can't update the viewer here, but we can use the sampler
                                    // through the backend command system
                                    if let Err(e) =
                                        backend.submit_command(RenderCommand::BindTexture {
                                            texture_id,
                                            slot: 0,
                                        })
                                    {
                                        log::error!("Failed to bind texture: {:?}", e);
                                    }
                                }
                                Err(e) => {
                                    log::error!("Failed to create sampler: {:?}", e);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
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
                    fps = frame_count as f32 / now.duration_since(last_fps_update).as_secs_f32();

                    log::info!("FPS: {:.1}, Avg frame time: {:.2}ms", fps, avg_frame_time);

                    frame_count = 0;
                    last_fps_update = now;
                }

                // Begin render pass
                if let Err(e) = backend.begin_pass(&*target) {
                    log::error!("Failed to begin render pass: {:?}", e);
                    return;
                }

                // Bind the texture
                if let Err(e) = backend.submit_command(RenderCommand::BindTexture {
                    texture_id,
                    slot: 0,
                }) {
                    log::error!("Failed to bind texture: {:?}", e);
                }

                // Render the scene
                if let Err(e) = app.render(&mut backend) {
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

                window.request_redraw();
            }
            Event::MainEventsCleared => {
                window.request_redraw();
            }
            _ => (),
        }
    });
}
