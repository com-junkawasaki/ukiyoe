// テクスチャエフェクト用のシンプルなUIウィジェット

use std::collections::HashMap;
use wgpu::util::DeviceExt;

// 色構造体
#[derive(Debug, Copy, Clone)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn white() -> Self {
        Self::new(1.0, 1.0, 1.0, 1.0)
    }

    pub fn black() -> Self {
        Self::new(0.0, 0.0, 0.0, 1.0)
    }

    pub fn transparent() -> Self {
        Self::new(0.0, 0.0, 0.0, 0.0)
    }

    pub fn gray(value: f32) -> Self {
        Self::new(value, value, value, 1.0)
    }

    pub fn as_array(&self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

// 矩形データ構造体
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Rect {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub color: [f32; 4],
}

// 頂点構造体
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 2],
    color: [f32; 4],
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
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 2]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x4,
                },
            ],
        }
    }
}

// UIウィジェットマネージャー
pub struct UIWidgetManager<'a> {
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    widgets: HashMap<String, Rect>,
    vertex_buffer: Option<wgpu::Buffer>,
    index_buffer: Option<wgpu::Buffer>,
    vertex_count: usize,
    screen_size: (u32, u32),
    needs_update: bool,
}

impl<'a> UIWidgetManager<'a> {
    pub fn new(
        device: &'a wgpu::Device,
        queue: &'a wgpu::Queue,
        format: wgpu::TextureFormat,
        screen_size: (u32, u32),
    ) -> Self {
        // シェーダーの作成
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("UI Widget Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("ui_widget.wgsl").into()),
        });

        // パイプラインレイアウトの作成
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("UI Widget Pipeline Layout"),
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });

        // レンダーパイプラインの作成
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("UI Widget Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Vertex::desc()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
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

        Self {
            device,
            queue,
            pipeline,
            widgets: HashMap::new(),
            vertex_buffer: None,
            index_buffer: None,
            vertex_count: 0,
            screen_size,
            needs_update: true,
        }
    }

    // ウィジェットの追加
    pub fn add_widget(&mut self, id: String, rect: Rect) {
        self.widgets.insert(id, rect);
        self.needs_update = true;
    }

    // ウィジェットの更新
    pub fn update_widget(&mut self, id: &str, rect: Rect) {
        if let Some(widget) = self.widgets.get_mut(id) {
            *widget = rect;
            self.needs_update = true;
        }
    }

    // ウィジェットの削除
    pub fn remove_widget(&mut self, id: &str) {
        if self.widgets.remove(id).is_some() {
            self.needs_update = true;
        }
    }

    // 画面サイズの更新
    pub fn resize(&mut self, width: u32, height: u32) {
        self.screen_size = (width, height);
        self.needs_update = true;
    }

    // バッファの更新
    fn update_buffers(&mut self) {
        if !self.needs_update {
            return;
        }

        // すべての矩形から頂点データを生成
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        for (i, rect) in self.widgets.values().enumerate() {
            let base_index = i * 4;

            // 画面座標からNDC座標への変換
            let x = (rect.pos[0] / self.screen_size.0 as f32) * 2.0 - 1.0;
            let y = 1.0 - (rect.pos[1] / self.screen_size.1 as f32) * 2.0;
            let width = (rect.size[0] / self.screen_size.0 as f32) * 2.0;
            let height = (rect.size[1] / self.screen_size.1 as f32) * 2.0;

            // 頂点データ
            vertices.push(Vertex {
                position: [x, y],
                color: rect.color,
            });
            vertices.push(Vertex {
                position: [x + width, y],
                color: rect.color,
            });
            vertices.push(Vertex {
                position: [x + width, y - height],
                color: rect.color,
            });
            vertices.push(Vertex {
                position: [x, y - height],
                color: rect.color,
            });

            // インデックスデータ
            indices.push(base_index as u16);
            indices.push((base_index + 1) as u16);
            indices.push((base_index + 2) as u16);
            indices.push(base_index as u16);
            indices.push((base_index + 2) as u16);
            indices.push((base_index + 3) as u16);
        }

        self.vertex_count = indices.len();

        // 頂点バッファの作成
        self.vertex_buffer = Some(self.device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("UI Widget Vertex Buffer"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            },
        ));

        // インデックスバッファの作成
        self.index_buffer = Some(self.device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("UI Widget Index Buffer"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            },
        ));

        self.needs_update = false;
    }

    // 描画処理
    pub fn render<'pass>(&'pass mut self, render_pass: &mut wgpu::RenderPass<'pass>) {
        if self.widgets.is_empty() {
            return;
        }

        // バッファの更新
        self.update_buffers();

        if self.vertex_count == 0 || self.vertex_buffer.is_none() || self.index_buffer.is_none() {
            return;
        }

        // 描画処理
        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_vertex_buffer(0, self.vertex_buffer.as_ref().unwrap().slice(..));
        render_pass.set_index_buffer(
            self.index_buffer.as_ref().unwrap().slice(..),
            wgpu::IndexFormat::Uint16,
        );
        render_pass.draw_indexed(0..self.vertex_count as u32, 0, 0..1);
    }
}

// ヘルパー関数: ボタンの作成
pub fn create_button(x: f32, y: f32, width: f32, height: f32, color: Color, _label: &str) -> Rect {
    Rect {
        pos: [x, y],
        size: [width, height],
        color: color.as_array(),
    }
}

// ヘルパー関数: スライダーの作成
pub fn create_slider(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    value: f32,
    bg_color: Color,
    fill_color: Color,
) -> (Rect, Rect) {
    let background = Rect {
        pos: [x, y],
        size: [width, height],
        color: bg_color.as_array(),
    };

    let fill = Rect {
        pos: [x, y],
        size: [width * value.max(0.0).min(1.0), height],
        color: fill_color.as_array(),
    };

    (background, fill)
}

// ヘルパー関数: パネルの作成
pub fn create_panel(x: f32, y: f32, width: f32, height: f32, color: Color) -> Rect {
    Rect {
        pos: [x, y],
        size: [width, height],
        color: color.as_array(),
    }
}
