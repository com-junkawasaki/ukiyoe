use futures::executor::block_on;
use image::GenericImageView;
use std::path::Path;
use std::time::Instant;
use wgpu::util::DeviceExt;
use winit::{
    event::*,
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};

mod ui_widget;
use ui_widget::{Color, UIWidgetManager};

struct State {
    surface: wgpu::Surface,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    num_indices: u32,
    diffuse_bind_group: wgpu::BindGroup,
    diffuse_texture: wgpu::Texture,
    diffuse_texture_view: wgpu::TextureView,
    texture_bind_group_layout: wgpu::BindGroupLayout,
    diffuse_sampler: wgpu::Sampler,
    effect_pipeline: Option<wgpu::RenderPipeline>,
    effect_bind_group: Option<wgpu::BindGroup>,
    effect_params_buffer: Option<wgpu::Buffer>,
    effect_params: EffectParams,
    start_time: Instant,
    use_effects: bool,
    // UIウィジェット関連
    ui_manager: Option<UIWidgetManager<'static>>,
    mouse_position: (f32, f32),
    is_mouse_down: bool,
    active_widget: Option<String>,
    current_texture_path: String,
    available_textures: Vec<String>,
    current_texture_index: usize,
}

// エフェクトのパラメータ
#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct EffectParams {
    effect_type: u32, // エフェクトの種類 (0: なし, 1: グレースケール, 2: セピア, 3: 波紋, 4: 色反転, 5: 彩度)
    intensity: f32,   // エフェクトの強度 (0.0 ~ 1.0)
    time: f32,        // 時間 (アニメーション用)
    _padding: u32,    // 16バイトアライメントのためのパディング
}

impl Default for EffectParams {
    fn default() -> Self {
        Self {
            effect_type: 0,
            intensity: 0.5,
            time: 0.0,
            _padding: 0,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    tex_coords: [f32; 2],
}

impl Vertex {
    fn desc<'a>() -> wgpu::VertexBufferLayout<'a> {
        use std::mem;
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}

const VERTICES: &[Vertex] = &[
    Vertex {
        position: [-0.5, 0.5, 0.0],
        tex_coords: [0.0, 0.0],
    }, // Top left
    Vertex {
        position: [0.5, 0.5, 0.0],
        tex_coords: [1.0, 0.0],
    }, // Top right
    Vertex {
        position: [0.5, -0.5, 0.0],
        tex_coords: [1.0, 1.0],
    }, // Bottom right
    Vertex {
        position: [-0.5, -0.5, 0.0],
        tex_coords: [0.0, 1.0],
    }, // Bottom left
];

const INDICES: &[u16] = &[0, 1, 2, 0, 2, 3];

impl State {
    async fn new(window: &Window) -> Self {
        let size = window.inner_size();

        // The instance is a handle to our GPU
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        // # Safety: window must be valid for the entire program
        let surface = unsafe { instance.create_surface(window) }.unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    features: wgpu::Features::empty(),
                    limits: wgpu::Limits::default(),
                    label: None,
                },
                None,
            )
            .await
            .unwrap();

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&device, &config);

        // 利用可能なテクスチャのリストを作成
        let available_textures = vec![
            "assets/sample_texture.png".to_string(),
            "assets/checkerboard_texture.png".to_string(),
            "assets/circles_texture.png".to_string(),
        ];
        let current_texture_path = available_textures[0].clone();

        // テクスチャをファイルから読み込む
        let diffuse_texture = Self::load_texture(&device, &queue, &current_texture_path).unwrap();
        let diffuse_texture_view =
            diffuse_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let diffuse_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let texture_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
                label: Some("texture_bind_group_layout"),
            });

        let diffuse_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&diffuse_texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&diffuse_sampler),
                },
            ],
            label: Some("diffuse_bind_group"),
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[&texture_bind_group_layout],
                push_constant_ranges: &[],
            });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex::desc()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        // エフェクトシェーダーとパイプラインの設定
        let effect_params = EffectParams::default();
        let effect_params_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Effect Params Buffer"),
            contents: bytemuck::cast_slice(&[effect_params]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let effect_params_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
                label: Some("effect_params_bind_group_layout"),
            });

        let effect_params_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &effect_params_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: effect_params_buffer.as_entire_binding(),
            }],
            label: Some("effect_params_bind_group"),
        });

        // エフェクトシェーダー
        let effect_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Effect Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader_effects.wgsl").into()),
        });

        // エフェクトパイプライン
        let effect_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Effect Pipeline Layout"),
                bind_group_layouts: &[&texture_bind_group_layout, &effect_params_bind_group_layout],
                push_constant_ranges: &[],
            });

        let effect_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Effect Pipeline"),
            layout: Some(&effect_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &effect_shader,
                entry_point: "vs_main",
                buffers: &[Vertex::desc()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &effect_shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Index Buffer"),
            contents: bytemuck::cast_slice(INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });

        let num_indices = INDICES.len() as u32;

        // UIWidgetManagerはnewの外で作成し、後で初期化する
        let state = Self {
            surface,
            device,
            queue,
            config,
            size,
            render_pipeline,
            vertex_buffer,
            index_buffer,
            num_indices,
            diffuse_bind_group,
            diffuse_texture,
            diffuse_texture_view,
            texture_bind_group_layout,
            diffuse_sampler,
            effect_pipeline: Some(effect_pipeline),
            effect_bind_group: Some(effect_params_bind_group),
            effect_params_buffer: Some(effect_params_buffer),
            effect_params,
            start_time: Instant::now(),
            use_effects: false,
            ui_manager: None,
            mouse_position: (0.0, 0.0),
            is_mouse_down: false,
            active_widget: None,
            current_texture_path,
            available_textures,
            current_texture_index: 0,
        };

        state
    }

    // テクスチャをファイルから読み込む関数を追加
    fn load_texture(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        path: &str,
    ) -> Result<wgpu::Texture, String> {
        // まずファイルパスが存在するか確認
        let path = Path::new(path);
        if !path.exists() {
            return Err(format!("テクスチャファイルが見つかりません: {:?}", path));
        }

        // 画像を読み込み
        let img = match image::open(path) {
            Ok(img) => img,
            Err(e) => return Err(format!("画像の読み込みに失敗しました: {}", e)),
        };

        let dimensions = img.dimensions();
        let rgba = img.to_rgba8();

        let texture_size = wgpu::Extent3d {
            width: dimensions.0,
            height: dimensions.1,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            size: texture_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            label: Some("diffuse_texture"),
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(4 * dimensions.0),
                rows_per_image: Some(dimensions.1),
            },
            texture_size,
        );

        Ok(texture)
    }

    fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);

            // UIマネージャーのリサイズ
            if let Some(ui_manager) = &mut self.ui_manager {
                ui_manager.resize(new_size.width, new_size.height);
            }

            // UIウィジェットの更新
            self.update_ui_widgets();
        }
    }

    fn input(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::KeyboardInput {
                input:
                    KeyboardInput {
                        state: ElementState::Pressed,
                        virtual_keycode: Some(key),
                        ..
                    },
                ..
            } => {
                match key {
                    // エフェクトの切り替え
                    VirtualKeyCode::E => {
                        self.use_effects = !self.use_effects;
                        self.update_ui_widgets();
                        true
                    }
                    // エフェクトタイプの変更
                    VirtualKeyCode::Key1 => {
                        self.effect_params.effect_type = 1; // グレースケール
                        self.update_ui_widgets();
                        true
                    }
                    VirtualKeyCode::Key2 => {
                        self.effect_params.effect_type = 2; // セピア
                        self.update_ui_widgets();
                        true
                    }
                    VirtualKeyCode::Key3 => {
                        self.effect_params.effect_type = 3; // 波紋
                        self.update_ui_widgets();
                        true
                    }
                    VirtualKeyCode::Key4 => {
                        self.effect_params.effect_type = 4; // 色反転
                        self.update_ui_widgets();
                        true
                    }
                    VirtualKeyCode::Key5 => {
                        self.effect_params.effect_type = 5; // 彩度調整
                        self.update_ui_widgets();
                        true
                    }
                    VirtualKeyCode::Key0 => {
                        self.effect_params.effect_type = 0; // エフェクトなし
                        self.update_ui_widgets();
                        true
                    }
                    // 強度の調整
                    VirtualKeyCode::Up => {
                        self.effect_params.intensity =
                            (self.effect_params.intensity + 0.1).min(1.0);
                        self.update_ui_widgets();
                        true
                    }
                    VirtualKeyCode::Down => {
                        self.effect_params.intensity =
                            (self.effect_params.intensity - 0.1).max(0.0);
                        self.update_ui_widgets();
                        true
                    }
                    // リロード - テクスチャを再読み込み
                    VirtualKeyCode::R => {
                        if let Err(e) = self.reload_texture(self.current_texture_path.clone()) {
                            eprintln!("テクスチャのリロードに失敗: {}", e);
                        }
                        true
                    }
                    // 次のテクスチャ
                    VirtualKeyCode::Right => {
                        if let Err(e) = self.next_texture() {
                            eprintln!("次のテクスチャの読み込みに失敗: {}", e);
                        }
                        true
                    }
                    // 前のテクスチャ
                    VirtualKeyCode::Left => {
                        if let Err(e) = self.prev_texture() {
                            eprintln!("前のテクスチャの読み込みに失敗: {}", e);
                        }
                        true
                    }
                    _ => false,
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse_position = (position.x as f32, position.y as f32);

                // スライダーの操作
                if self.is_mouse_down && self.active_widget == Some("intensity_slider".to_string())
                {
                    let slider_x = 20.0;
                    let slider_width = 200.0;
                    let mouse_x = self.mouse_position.0;

                    if mouse_x >= slider_x && mouse_x <= slider_x + slider_width {
                        let new_intensity = ((mouse_x - slider_x) / slider_width).max(0.0).min(1.0);
                        self.effect_params.intensity = new_intensity;
                        self.update_ui_widgets();
                    }

                    true
                } else {
                    false
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                match state {
                    ElementState::Pressed => {
                        self.is_mouse_down = true;

                        // スライダーのクリック判定
                        let slider_x = 20.0;
                        let slider_y = 60.0;
                        let slider_width = 200.0;
                        let slider_height = 20.0;

                        let mouse_x = self.mouse_position.0;
                        let mouse_y = self.mouse_position.1;

                        if mouse_x >= slider_x
                            && mouse_x <= slider_x + slider_width
                            && mouse_y >= slider_y
                            && mouse_y <= slider_y + slider_height
                        {
                            self.active_widget = Some("intensity_slider".to_string());

                            // スライダー値の更新
                            let new_intensity =
                                ((mouse_x - slider_x) / slider_width).max(0.0).min(1.0);
                            self.effect_params.intensity = new_intensity;
                            self.update_ui_widgets();

                            true
                        } else {
                            // エフェクトボタンのクリック判定
                            let button_x = 20.0;
                            let button_width = 30.0;
                            let button_height = 30.0;
                            let button_spacing = 5.0;
                            let button_y = 20.0;

                            for i in 0..6 {
                                let x = button_x + (button_width + button_spacing) * i as f32;

                                if mouse_x >= x
                                    && mouse_x <= x + button_width
                                    && mouse_y >= button_y
                                    && mouse_y <= button_y + button_height
                                {
                                    self.effect_params.effect_type = i;
                                    self.update_ui_widgets();
                                    return true;
                                }
                            }

                            // トグルボタンのクリック判定
                            let toggle_x = 20.0;
                            let toggle_y = 100.0;
                            let toggle_width = 100.0;
                            let toggle_height = 30.0;

                            if mouse_x >= toggle_x
                                && mouse_x <= toggle_x + toggle_width
                                && mouse_y >= toggle_y
                                && mouse_y <= toggle_y + toggle_height
                            {
                                self.use_effects = !self.use_effects;
                                self.update_ui_widgets();
                                return true;
                            }

                            false
                        }
                    }
                    ElementState::Released => {
                        self.is_mouse_down = false;
                        self.active_widget = None;
                        false
                    }
                }
            }
            _ => false,
        }
    }

    // UIウィジェットの初期化・更新
    fn initialize_ui(&mut self) {
        let device = &self.device;
        let queue = &self.queue;
        let format = self.config.format;
        let screen_size = (self.size.width, self.size.height);

        let mut ui_manager = UIWidgetManager::new(device, queue, format, screen_size);

        // 背景パネル
        ui_manager.add_widget(
            "background_panel".to_string(),
            ui_widget::create_panel(10.0, 10.0, 220.0, 180.0, Color::new(0.1, 0.1, 0.1, 0.8)),
        );

        // タイトル
        let effect_name = match self.effect_params.effect_type {
            0 => "なし",
            1 => "グレースケール",
            2 => "セピア",
            3 => "波紋",
            4 => "色反転",
            5 => "彩度調整",
            _ => "不明",
        };

        ui_manager.add_widget(
            "title_panel".to_string(),
            ui_widget::create_panel(15.0, 15.0, 210.0, 25.0, Color::new(0.2, 0.2, 0.3, 1.0)),
        );

        // エフェクト情報ラベル
        ui_manager.add_widget(
            "effect_label".to_string(),
            ui_widget::create_button(
                20.0,
                15.0,
                200.0,
                25.0,
                Color::new(0.2, 0.2, 0.3, 1.0),
                &format!("効果: {}", effect_name),
            ),
        );

        // エフェクトタイプボタン
        let button_x = 20.0;
        let button_width = 30.0;
        let button_height = 30.0;
        let button_spacing = 5.0;
        let button_y = 50.0;

        for i in 0..6 {
            let x = button_x + (button_width + button_spacing) * i as f32;
            let color = if self.effect_params.effect_type == i {
                Color::new(0.2, 0.6, 1.0, 1.0) // 選択中
            } else {
                Color::new(0.3, 0.3, 0.3, 1.0) // 非選択
            };

            ui_manager.add_widget(
                format!("effect_button_{}", i),
                ui_widget::create_button(
                    x,
                    button_y,
                    button_width,
                    button_height,
                    color,
                    &i.to_string(),
                ),
            );
        }

        // 強度スライダー
        let (bg, fill) = ui_widget::create_slider(
            20.0,
            90.0,
            200.0,
            20.0,
            self.effect_params.intensity,
            Color::new(0.2, 0.2, 0.2, 1.0),
            Color::new(0.2, 0.6, 1.0, 1.0),
        );

        ui_manager.add_widget("intensity_slider_bg".to_string(), bg);
        ui_manager.add_widget("intensity_slider_fill".to_string(), fill);

        // 強度値表示
        ui_manager.add_widget(
            "intensity_value".to_string(),
            ui_widget::create_button(
                130.0,
                90.0,
                80.0,
                20.0,
                Color::new(0.2, 0.2, 0.3, 0.7),
                &format!("{:.1}%", self.effect_params.intensity * 100.0),
            ),
        );

        // エフェクトのオン/オフトグル
        let toggle_color = if self.use_effects {
            Color::new(0.2, 0.8, 0.2, 1.0) // オン
        } else {
            Color::new(0.8, 0.2, 0.2, 1.0) // オフ
        };

        ui_manager.add_widget(
            "effect_toggle".to_string(),
            ui_widget::create_button(
                20.0,
                120.0,
                200.0,
                30.0,
                toggle_color,
                if self.use_effects {
                    "エフェクト: 有効"
                } else {
                    "エフェクト: 無効"
                },
            ),
        );

        // テクスチャ情報の表示を追加
        let texture_path = Path::new(&self.current_texture_path);
        let texture_name = texture_path
            .file_name()
            .unwrap_or_else(|| std::ffi::OsStr::new("unknown"))
            .to_string_lossy();

        ui_manager.add_widget(
            "texture_info".to_string(),
            ui_widget::create_button(
                20.0,
                160.0,
                200.0,
                25.0,
                Color::new(0.2, 0.2, 0.3, 0.7),
                &format!("テクスチャ: {}", texture_name),
            ),
        );

        // 安全でない方法だが、開発用として一時的に使用
        self.ui_manager = Some(unsafe { std::mem::transmute(ui_manager) });
    }

    // UIウィジェットの更新
    fn update_ui_widgets(&mut self) {
        // 既存のUIマネージャーは破棄して新しく作り直す（ライフタイム問題の回避策）
        self.initialize_ui();
    }

    fn update(&mut self) {
        // 時間の更新
        self.effect_params.time = self.start_time.elapsed().as_secs_f32();

        // パラメーターバッファの更新
        if let Some(buffer) = &self.effect_params_buffer {
            self.queue
                .write_buffer(buffer, 0, bytemuck::cast_slice(&[self.effect_params]));
        }
    }

    fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.05,
                            g: 0.05,
                            b: 0.05,
                            a: 1.0,
                        }),
                        store: true,
                    },
                })],
                depth_stencil_attachment: None,
            });

            if self.use_effects
                && self.effect_pipeline.is_some()
                && self.effect_bind_group.is_some()
            {
                // エフェクトを使用する場合
                render_pass.set_pipeline(self.effect_pipeline.as_ref().unwrap());
                render_pass.set_bind_group(0, &self.diffuse_bind_group, &[]);
                render_pass.set_bind_group(1, self.effect_bind_group.as_ref().unwrap(), &[]);
            } else {
                // 通常のレンダリング
                render_pass.set_pipeline(&self.render_pipeline);
                render_pass.set_bind_group(0, &self.diffuse_bind_group, &[]);
            }

            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..self.num_indices, 0, 0..1);

            // UIの描画
            if let Some(ui_manager) = &mut self.ui_manager {
                // 安全でない実装だが、開発用として一時的に使用
                let ui_manager: &mut UIWidgetManager = unsafe { std::mem::transmute(ui_manager) };
                ui_manager.render(&mut render_pass);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    // テクスチャのリロード機能
    fn reload_texture(&mut self, texture_path: String) -> Result<(), String> {
        // 新しいテクスチャをロード
        let new_texture = match Self::load_texture(&self.device, &self.queue, &texture_path) {
            Ok(texture) => texture,
            Err(e) => return Err(e),
        };

        // 古いテクスチャを置き換え
        self.diffuse_texture = new_texture;
        self.diffuse_texture_view = self
            .diffuse_texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // 新しいバインドグループを作成
        self.diffuse_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &self.texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&self.diffuse_texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.diffuse_sampler),
                },
            ],
            label: Some("diffuse_bind_group"),
        });

        // 現在のテクスチャパスを更新
        self.current_texture_path = texture_path;

        Ok(())
    }

    // 次のテクスチャに切り替え
    fn next_texture(&mut self) -> Result<(), String> {
        if self.available_textures.is_empty() {
            return Err("利用可能なテクスチャがありません".to_string());
        }

        self.current_texture_index =
            (self.current_texture_index + 1) % self.available_textures.len();
        let next_texture = self.available_textures[self.current_texture_index].clone();

        self.reload_texture(next_texture)
    }

    // 前のテクスチャに切り替え
    fn prev_texture(&mut self) -> Result<(), String> {
        if self.available_textures.is_empty() {
            return Err("利用可能なテクスチャがありません".to_string());
        }

        self.current_texture_index = if self.current_texture_index == 0 {
            self.available_textures.len() - 1
        } else {
            self.current_texture_index - 1
        };

        let prev_texture = self.available_textures[self.current_texture_index].clone();
        self.reload_texture(prev_texture)
    }
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Texture Effects Example")
        .with_inner_size(winit::dpi::LogicalSize::new(800, 600))
        .build(&event_loop)
        .unwrap();

    let mut state = block_on(State::new(&window));

    // UIウィジェットの初期化
    state.initialize_ui();

    let mut last_render_time = Instant::now();

    // ヘルプテキストの表示
    println!("Controls:");
    println!("E - Toggle effects on/off");
    println!("0-5 - Change effect type (0: None, 1: Grayscale, 2: Sepia, 3: Ripple, 4: Invert, 5: Saturation)");
    println!("Up/Down - Adjust effect intensity");
    println!("Left/Right - Switch between textures");
    println!("R - Reload current texture");
    println!("Mouse - Interact with UI widgets");
    println!("Esc - Exit");

    event_loop.run(move |event, _, control_flow| {
        match event {
            Event::WindowEvent {
                ref event,
                window_id,
            } if window_id == window.id() => {
                if !state.input(event) {
                    match event {
                        WindowEvent::CloseRequested
                        | WindowEvent::KeyboardInput {
                            input:
                                KeyboardInput {
                                    state: ElementState::Pressed,
                                    virtual_keycode: Some(VirtualKeyCode::Escape),
                                    ..
                                },
                            ..
                        } => *control_flow = ControlFlow::Exit,
                        WindowEvent::Resized(physical_size) => {
                            state.resize(*physical_size);
                        }
                        WindowEvent::ScaleFactorChanged { new_inner_size, .. } => {
                            state.resize(**new_inner_size);
                        }
                        _ => {}
                    }
                }
            }
            Event::RedrawRequested(window_id) if window_id == window.id() => {
                state.update();

                match state.render() {
                    Ok(_) => {}
                    Err(wgpu::SurfaceError::Lost) => state.resize(state.size),
                    Err(wgpu::SurfaceError::OutOfMemory) => *control_flow = ControlFlow::Exit,
                    Err(e) => eprintln!("{:?}", e),
                }

                // FPS制限とパフォーマンス表示
                let current_time = Instant::now();
                let frame_time = current_time.duration_since(last_render_time);
                let fps = 1.0 / frame_time.as_secs_f32();
                let effect_name = match state.effect_params.effect_type {
                    0 => "None",
                    1 => "Grayscale",
                    2 => "Sepia",
                    3 => "Ripple",
                    4 => "Invert",
                    5 => "Saturation",
                    _ => "Unknown",
                };

                window.set_title(&format!(
                    "Texture Effects - FPS: {:.1} - Effect: {} (Intensity: {:.2}) - {}",
                    fps,
                    effect_name,
                    state.effect_params.intensity,
                    if state.use_effects { "ON" } else { "OFF" }
                ));

                last_render_time = current_time;
            }
            Event::MainEventsCleared => {
                window.request_redraw();
            }
            _ => {}
        }
    });
}
