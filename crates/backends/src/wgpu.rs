use anyhow::{anyhow, Result};
use std::any::Any;
use std::collections::HashMap;

// Add conditional imports based on platform
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;

// WASM specific implementation
#[cfg(target_arch = "wasm32")]
use std::rc::Rc as SyncWrapper;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc as SyncWrapper;

use crate::common::{
    AddressMode, FilterMode, ImageData, RenderBackend, RenderCommand, RenderTarget,
    SamplerDescriptor, ShaderType, TextureDescriptor, TextureFormat, TextureUsage,
};

/// Convert from gftd texture format to wgpu texture format
fn to_wgpu_texture_format(format: TextureFormat) -> wgpu::TextureFormat {
    match format {
        TextureFormat::RGBA8Unorm => wgpu::TextureFormat::Rgba8Unorm,
        TextureFormat::RGBA8Srgb => wgpu::TextureFormat::Rgba8UnormSrgb,
        TextureFormat::BGRA8Unorm => wgpu::TextureFormat::Bgra8Unorm,
        TextureFormat::BGRA8Srgb => wgpu::TextureFormat::Bgra8UnormSrgb,
        TextureFormat::R8Unorm => wgpu::TextureFormat::R8Unorm,
        TextureFormat::RG8Unorm => wgpu::TextureFormat::Rg8Unorm,
        TextureFormat::RGB8Unorm => wgpu::TextureFormat::Rgba8Unorm, // wgpu doesn't have RGB8, so we use RGBA8
        TextureFormat::RGB8Srgb => wgpu::TextureFormat::Rgba8UnormSrgb, // wgpu doesn't have RGB8, so we use RGBA8
        TextureFormat::RGBA16Float => wgpu::TextureFormat::Rgba16Float,
        TextureFormat::RGBA32Float => wgpu::TextureFormat::Rgba32Float,
        TextureFormat::Depth32Float => wgpu::TextureFormat::Depth32Float,
        TextureFormat::Depth24Stencil8 => wgpu::TextureFormat::Depth24PlusStencil8,
    }
}

/// Convert from gftd texture usage to wgpu texture usage
fn to_wgpu_texture_usage(usage: TextureUsage) -> wgpu::TextureUsages {
    let mut result = wgpu::TextureUsages::empty();

    if usage.contains(TextureUsage::SHADER_READ) {
        result |= wgpu::TextureUsages::TEXTURE_BINDING;
    }

    if usage.contains(TextureUsage::SHADER_WRITE) {
        result |= wgpu::TextureUsages::STORAGE_BINDING;
    }

    if usage.contains(TextureUsage::RENDER_TARGET) {
        result |= wgpu::TextureUsages::RENDER_ATTACHMENT;
    }

    if usage.contains(TextureUsage::COPY_SRC) {
        result |= wgpu::TextureUsages::COPY_SRC;
    }

    if usage.contains(TextureUsage::COPY_DST) {
        result |= wgpu::TextureUsages::COPY_DST;
    }

    result
}

/// Convert from gftd filter mode to wgpu filter mode
fn to_wgpu_filter_mode(mode: FilterMode) -> wgpu::FilterMode {
    match mode {
        FilterMode::Nearest => wgpu::FilterMode::Nearest,
        FilterMode::Linear => wgpu::FilterMode::Linear,
    }
}

/// Convert from gftd address mode to wgpu address mode
fn to_wgpu_address_mode(mode: AddressMode) -> wgpu::AddressMode {
    match mode {
        AddressMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
        AddressMode::Repeat => wgpu::AddressMode::Repeat,
        AddressMode::MirrorRepeat => wgpu::AddressMode::MirrorRepeat,
    }
}

/// WGPU-based render target descriptor
pub struct WgpuTarget {
    id: u64,
    width: u32,
    height: u32,
}

impl WgpuTarget {
    fn new(id: u64, width: u32, height: u32) -> Self {
        Self { id, width, height }
    }
}

impl RenderTarget for WgpuTarget {
    fn id(&self) -> u64 {
        self.id
    }

    fn width(&self) -> u32 {
        self.width
    }

    fn height(&self) -> u32 {
        self.height
    }
}

/// Texture resource wrapper
struct TextureResource {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
    depth: u32,
}

/// WGPU-based rendering backend
pub struct WgpuBackend {
    instance: wgpu::Instance,
    adapter: Option<wgpu::Adapter>,
    device: Option<wgpu::Device>,
    queue: Option<wgpu::Queue>,
    current_encoder: Option<wgpu::CommandEncoder>,
    current_render_pass: Option<Box<wgpu::RenderPass<'static>>>,
    shaders: HashMap<u64, wgpu::ShaderModule>,
    next_shader_id: u64,
    textures: HashMap<u64, TextureResource>,
    next_texture_id: u64,
    samplers: HashMap<u64, wgpu::Sampler>,
    next_sampler_id: u64,
    bound_textures: HashMap<u32, u64>, // slot -> texture_id
    surfaces: HashMap<u64, (wgpu::Surface<'static>, wgpu::SurfaceConfiguration)>,
    next_target_id: u64,
    // Added fields for WebAssembly compatibility
    width: u32,
    height: u32,
    pipelines: HashMap<u64, wgpu::RenderPipeline>,
    buffers: HashMap<u64, wgpu::Buffer>,
    bind_groups: HashMap<u64, wgpu::BindGroup>,
}

impl WgpuBackend {
    /// Create a new WGPU backend
    pub fn new() -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            dx12_shader_compiler: Default::default(),
            flags: wgpu::InstanceFlags::default(),
            gles_minor_version: wgpu::Gles3MinorVersion::default(),
        });

        Ok(Self {
            instance,
            adapter: None,
            device: None,
            queue: None,
            current_encoder: None,
            current_render_pass: None,
            shaders: HashMap::new(),
            next_shader_id: 1,
            textures: HashMap::new(),
            next_texture_id: 1,
            samplers: HashMap::new(),
            next_sampler_id: 1,
            bound_textures: HashMap::new(),
            surfaces: HashMap::new(),
            next_target_id: 1,
            // Initialize new fields
            width: 800,
            height: 600,
            pipelines: HashMap::new(),
            buffers: HashMap::new(),
            bind_groups: HashMap::new(),
        })
    }

    /// Ensures the adapter is initialized.
    /// This function takes `&mut self` because it might initialize the adapter,
    /// but it doesn't hold the borrow after returning.
    /// Callers should borrow `self.adapter` immutably after calling this.
    async fn ensure_adapter_initialized(&mut self) -> Result<()> {
        if self.adapter.is_none() {
            // Create adapter options based on backend features or user preferences
            let adapter_options = wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(), // Or HighPerformance
                force_fallback_adapter: false,
                compatible_surface: None, // No surface needed just for adapter/device
            };

            let adapter = self
                .instance
                .request_adapter(&adapter_options)
                .await
                .ok_or_else(|| anyhow!("Failed to request adapter"))?;
            self.adapter = Some(adapter);
        }
        Ok(())
    }

    /// Ensures the device and queue are initialized.
    /// This function takes `&mut self` because it might initialize them,
    /// but it doesn't hold the borrow after returning.
    /// Callers should borrow `self.device` and `self.queue` immutably after calling this.
    async fn ensure_device_queue_initialized(&mut self) -> Result<()> {
        if self.device.is_none() || self.queue.is_none() {
            // First, ensure adapter is initialized
            self.ensure_adapter_initialized().await?;

            let adapter = self
                .adapter
                .as_ref()
                .ok_or_else(|| anyhow!("Adapter not initialized"))?;

            // Configure features based on target
            #[cfg(target_arch = "wasm32")]
            let features = wgpu::Features::empty();
            #[cfg(not(target_arch = "wasm32"))]
            let features = wgpu::Features::TEXTURE_BINDING_ARRAY 
                | wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING 
                | wgpu::Features::UNIFORM_BUFFER_AND_STORAGE_TEXTURE_ARRAY_NON_UNIFORM_INDEXING;

            // Request device with more careful error handling for wasm
            #[cfg(target_arch = "wasm32")]
            let device_request = adapter.request_device(
                &wgpu::DeviceDescriptor {
                    required_features: features,
                    required_limits: wgpu::Limits::downlevel_webgl2_defaults(),
                    label: Some("GFTD Device"),
                },
                None, // Trace path
            ).await;

            #[cfg(not(target_arch = "wasm32"))]
            let device_request = adapter.request_device(
                &wgpu::DeviceDescriptor {
                    required_features: features,
                    required_limits: wgpu::Limits::default(),
                    label: Some("GFTD Device"),
                },
                None, // Trace path
            ).await;

            // Handle result
            match device_request {
                Ok((device, queue)) => {
                    self.device = Some(device);
                    self.queue = Some(queue);
                }
                Err(e) => {
                    return Err(anyhow!("Failed to create device: {:?}", e));
                }
            }
        }
        Ok(())
    }
}

impl RenderBackend for WgpuBackend {
    fn init(&mut self) -> Result<()> {
        // Pre-initialize adapter and device/queue to avoid blocking later
        futures::executor::block_on(self.ensure_adapter_initialized())?;
        futures::executor::block_on(self.ensure_device_queue_initialized())?;
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn create_window_target(&mut self, window: &dyn Any) -> Result<Box<dyn RenderTarget>> {
        // Ensure adapter and device/queue are initialized
        futures::executor::block_on(self.ensure_adapter_initialized())?;
        futures::executor::block_on(self.ensure_device_queue_initialized())?;

        // Now borrow the initialized components immutably
        let adapter = self
            .adapter
            .as_ref()
            .ok_or_else(|| anyhow!("Adapter not initialized"))?;
        let device = self
            .device
            .as_ref()
            .ok_or_else(|| anyhow!("Device not initialized"))?;

        // Different handling for web vs native
        #[cfg(target_arch = "wasm32")]
        let (surface, width, height) = {
            // For WebAssembly, we expect a web_sys::HtmlCanvasElement
            use web_sys::HtmlCanvasElement;
            
            let canvas = match window.downcast_ref::<HtmlCanvasElement>() {
                Some(canvas) => canvas,
                None => return Err(anyhow!("Window is not an HtmlCanvasElement")),
            };
            
            let width = canvas.width();
            let height = canvas.height();
            
            // Create the surface from the canvas
            // For WebAssembly, we need to use the wgpu wasm version
            let surface = unsafe {
                self.instance.create_surface_unsafe(
                    wgpu::SurfaceTargetUnsafe::WebCanvas(canvas.clone())
                )?
            };
            
            (surface, width, height)
        };

        #[cfg(not(target_arch = "wasm32"))]
        let (surface, width, height) = {
            // Extract raw window handle from Any
            let window_handle = match window.downcast_ref::<winit::window::Window>() {
                Some(w) => w, // Keep the reference for create_surface
                None => return Err(anyhow!("Window is not a winit Window")),
            };
            
            // Create the surface using the handle
            let surface = unsafe {
                self.instance.create_surface_unsafe(
                    wgpu::SurfaceTargetUnsafe::from_window(&window_handle)?
                )?
            };
            
            let size = window_handle.inner_size();
            let width = size.width;
            let height = size.height;
            
            (surface, width, height)
        };

        // Configure the surface (common for both platforms)
        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities.formats[0]; // Choose the first preferred format

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo, // Or another desired mode
            alpha_mode: capabilities.alpha_modes[0], // Choose preferred alpha mode
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        
        // Use the previously borrowed immutable device reference
        surface.configure(device, &config);

        // Generate ID and store surface/config
        let target_id = self.next_target_id;
        self.next_target_id += 1;
        
        // Force surface to 'static - requires window handle to live long enough
        let surface_static = unsafe { std::mem::transmute::<_, wgpu::Surface<'static>>(surface) };
        self.surfaces.insert(target_id, (surface_static, config));

        // Create and return the WgpuTarget descriptor
        let target = WgpuTarget::new(target_id, width, height);

        Ok(Box::new(target))
    }

    fn begin_pass(&mut self, target: &dyn RenderTarget) -> Result<()> {
        if self.current_render_pass.is_some() {
            return Err(anyhow!("A render pass is already in progress"));
        }

        // Ensure device/queue first
        futures::executor::block_on(self.ensure_device_queue_initialized())?;
        let device = self
            .device
            .as_ref()
            .ok_or_else(|| anyhow!("Device not initialized"))?;

        // Get target ID
        let target_id = target.id();

        // Now borrow surfaces immutably
        let (surface, _) = self
            .surfaces
            .get(&target_id)
            .ok_or_else(|| anyhow!("Surface not found for target id: {}", target_id))?;

        // Get the current texture from the retrieved surface
        let frame = surface.get_current_texture().map_err(|e| {
            anyhow!(
                "Failed to get current texture for target {}: {:?}",
                target_id,
                e
            )
        })?;

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Create encoder using the immutable device borrow
        let encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        self.current_encoder = Some(encoder);

        // Using this unsafe block to create a static lifetime for render_pass
        // In a real implementation, this would require more careful handling
        unsafe {
            let render_pass = std::mem::transmute::<_, wgpu::RenderPass<'static>>(
                self.current_encoder.as_mut().unwrap().begin_render_pass(
                    &wgpu::RenderPassDescriptor {
                        label: Some("Main Render Pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color {
                                    r: 0.1,
                                    g: 0.2,
                                    b: 0.3,
                                    a: 1.0,
                                }),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        occlusion_query_set: None,
                        timestamp_writes: None,
                    },
                ),
            );

            // Boxで包んで'staticライフタイムの問題を回避
            self.current_render_pass = Some(Box::new(render_pass));
        }

        Ok(())
    }

    fn end_pass(&mut self) -> Result<()> {
        if self.current_render_pass.is_none() {
            return Err(anyhow!("No render pass is in progress"));
        }

        // Drop the render pass
        self.current_render_pass = None;

        Ok(())
    }

    fn submit_command(&mut self, command: RenderCommand) -> Result<()> {
        match command {
            RenderCommand::Clear {
                color,
                depth: _depth,
                stencil: _stencil,
            } => {
                // Get current render pass
                if let Some(render_pass) = &mut self.current_render_pass {
                    render_pass.set_blend_constant(wgpu::Color::WHITE);
                    
                    // Apply clear values
                    if let Some(_color) = color {
                        render_pass.set_viewport(
                            0.0,
                            0.0,
                            // TODO: Get actual dimensions
                            800.0,
                            600.0,
                            0.0,
                            1.0,
                        );
                    }
                    Ok(())
                } else {
                    Err(anyhow!("No active render pass for Clear command"))
                }
            }
            RenderCommand::DrawTriangles {
                vertex_start,
                vertex_count,
                instance_count,
            } => {
                if let Some(pass) = &mut self.current_render_pass {
                    pass.draw(vertex_start..vertex_start + vertex_count, 0..instance_count);
                    Ok(())
                } else {
                    Err(anyhow!("No render pass is in progress"))
                }
            }
            RenderCommand::DrawIndexed {
                index_count,
                instance_count,
                first_index,
                base_vertex,
                first_instance,
            } => {
                if let Some(pass) = &mut self.current_render_pass {
                    pass.draw_indexed(
                        first_index..first_index + index_count,
                        base_vertex,
                        first_instance..first_instance + instance_count,
                    );
                    Ok(())
                } else {
                    Err(anyhow!("No render pass is in progress"))
                }
            }
            RenderCommand::SetScissor {
                x,
                y,
                width,
                height,
            } => {
                if let Some(pass) = &mut self.current_render_pass {
                    pass.set_scissor_rect(x, y, width, height);
                    Ok(())
                } else {
                    Err(anyhow!("No render pass is in progress"))
                }
            }
            RenderCommand::PushDebugGroup { name } => {
                if let Some(pass) = &mut self.current_render_pass {
                    pass.push_debug_group(&name);
                    Ok(())
                } else {
                    Err(anyhow!("No render pass is in progress"))
                }
            }
            RenderCommand::PopDebugGroup => {
                if let Some(pass) = &mut self.current_render_pass {
                    pass.pop_debug_group();
                    Ok(())
                } else {
                    Err(anyhow!("No render pass is in progress"))
                }
            }
            RenderCommand::BindTexture { texture_id, slot } => {
                // This would bind the texture in a real implementation
                self.bound_textures.insert(slot, texture_id);
                Ok(())
            }
            RenderCommand::UnbindTexture { slot } => {
                self.bound_textures.remove(&slot);
                Ok(())
            }
            RenderCommand::ClearColor([_r, _g, _b, _a]) => {
                // Get current render pass
                if let Some(render_pass) = &mut self.current_render_pass {
                    // In wgpu, render passes are created with a clear color,
                    // so we would need to set viewport or use another approach
                    render_pass.set_viewport(
                        0.0,
                        0.0,
                        // Use dimensions from the active surface
                        self.width as f32,
                        self.height as f32,
                        0.0,
                        1.0,
                    );
                    Ok(())
                } else {
                    Err(anyhow!("No active render pass for ClearColor command"))
                }
            }
            RenderCommand::BindPipeline(pipeline_id) => {
                // Get current render pass
                if let Some(render_pass) = &mut self.current_render_pass {
                    // Get the pipeline from storage
                    if let Some(pipeline) = self.pipelines.get(&pipeline_id) {
                        render_pass.set_pipeline(pipeline);
                        Ok(())
                    } else {
                        Err(anyhow!("Pipeline not found: {}", pipeline_id))
                    }
                } else {
                    Err(anyhow!("No active render pass for BindPipeline command"))
                }
            }
            RenderCommand::BindVertexBuffer(buffer_id, slot) => {
                // Get current render pass
                if let Some(render_pass) = &mut self.current_render_pass {
                    // Get the buffer from storage
                    if let Some(buffer) = self.buffers.get(&buffer_id) {
                        render_pass.set_vertex_buffer(slot, buffer.slice(..));
                        Ok(())
                    } else {
                        Err(anyhow!("Buffer not found: {}", buffer_id))
                    }
                } else {
                    Err(anyhow!("No active render pass for BindVertexBuffer command"))
                }
            }
            RenderCommand::BindBindGroup(index, bind_group_id) => {
                // Get current render pass
                if let Some(render_pass) = &mut self.current_render_pass {
                    // Get the bind group from storage
                    if let Some(bind_group) = self.bind_groups.get(&bind_group_id) {
                        render_pass.set_bind_group(index, bind_group, &[]);
                        Ok(())
                    } else {
                        Err(anyhow!("Bind group not found: {}", bind_group_id))
                    }
                } else {
                    Err(anyhow!("No active render pass for BindBindGroup command"))
                }
            }
            RenderCommand::DrawInstanced(vertex_count, instance_count, first_vertex, first_instance) => {
                // Get current render pass
                if let Some(render_pass) = &mut self.current_render_pass {
                    // Draw the instances - convert to proper Range objects
                    let vertices = first_vertex..(first_vertex + vertex_count);
                    let instances = first_instance..(first_instance + instance_count);
                    render_pass.draw(vertices, instances);
                    Ok(())
                } else {
                    Err(anyhow!("No active render pass for DrawInstanced command"))
                }
            }
        }
    }

    fn flush(&mut self) -> Result<()> {
        if let Some(encoder) = self.current_encoder.take() {
            // Ensure queue is initialized
            futures::executor::block_on(self.ensure_device_queue_initialized())?;
            let queue = self
                .queue
                .as_ref()
                .ok_or_else(|| anyhow!("Queue not initialized"))?;

            queue.submit(std::iter::once(encoder.finish()));
        }

        Ok(())
    }

    fn resize(&mut self, target: &dyn RenderTarget, width: u32, height: u32) -> Result<()> {
        // Ensure device/queue first
        futures::executor::block_on(self.ensure_device_queue_initialized())?;
        let device = self
            .device
            .as_ref()
            .ok_or_else(|| anyhow!("Device not initialized"))?;

        // Get target ID
        let target_id = target.id();

        // Now borrow surfaces mutably
        let (surface, config) = self
            .surfaces
            .get_mut(&target_id)
            .ok_or_else(|| anyhow!("Surface not found for target id: {}", target_id))?;

        // Update config and reconfigure surface
        config.width = width;
        config.height = height;
        // Use the previously borrowed immutable device reference
        surface.configure(device, &config);

        // We also need to update the width/height in the WgpuTarget descriptor itself,
        // which requires a mutable borrow of the target. This highlights a design issue:
        // RenderTarget probably shouldn't be passed as &dyn RenderTarget here if mutation is needed.
        // For now, we'll skip updating the WgpuTarget struct's width/height,
        // assuming users will get the new dimensions via the RenderTarget trait methods
        // after resize (which will read from the potentially outdated WgpuTarget state).
        // A better design might involve returning a new RenderTarget or using interior mutability.

        Ok(())
    }

    fn create_shader(&mut self, source: &str, shader_type: ShaderType) -> Result<u64> {
        // Ensure device/queue initialized
        futures::executor::block_on(self.ensure_device_queue_initialized())?;
        let device = self
            .device
            .as_ref()
            .ok_or_else(|| anyhow!("Device not initialized"))?;

        let shader_source = match shader_type {
            ShaderType::Vertex => format!("#define VERTEX_SHADER\n{}", source),
            ShaderType::Fragment => format!("#define FRAGMENT_SHADER\n{}", source),
            ShaderType::Compute => format!("#define COMPUTE_SHADER\n{}", source),
            ShaderType::Wgsl => source.to_string(), // WGSL doesn't need preprocessing
        };

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("GFTD Shader"),
            source: wgpu::ShaderSource::Wgsl(shader_source.into()),
        });

        let id = self.next_shader_id;
        self.next_shader_id += 1;

        self.shaders.insert(id, shader);

        Ok(id)
    }

    fn destroy_shader(&mut self, shader_id: u64) -> Result<()> {
        self.shaders.remove(&shader_id);
        Ok(())
    }

    fn create_texture(
        &mut self,
        descriptor: &TextureDescriptor,
        data: Option<ImageData<'_>>,
    ) -> Result<u64> {
        // Ensure device/queue initialized
        futures::executor::block_on(self.ensure_device_queue_initialized())?;
        let device = self
            .device
            .as_ref()
            .ok_or_else(|| anyhow!("Device not initialized"))?;
        let queue = self
            .queue
            .as_ref()
            .ok_or_else(|| anyhow!("Queue not initialized"))?;

        let format = to_wgpu_texture_format(descriptor.format);
        let usage = to_wgpu_texture_usage(descriptor.usage);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: descriptor.label.as_deref(),
            size: wgpu::Extent3d {
                width: descriptor.width,
                height: descriptor.height,
                depth_or_array_layers: descriptor.depth,
            },
            mip_level_count: descriptor.mip_level_count,
            sample_count: descriptor.sample_count,
            dimension: if descriptor.depth > 1 {
                wgpu::TextureDimension::D3
            } else {
                wgpu::TextureDimension::D2
            },
            format,
            usage,
            view_formats: &[],
        });

        // Create a view
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        // Upload data if provided
        if let Some(data) = data {
            let bytes_per_pixel = match descriptor.format {
                TextureFormat::R8Unorm => 1,
                TextureFormat::RG8Unorm => 2,
                TextureFormat::RGB8Unorm | TextureFormat::RGB8Srgb => 3,
                _ => 4, // Default to 4 bytes per pixel for other formats
            };

            let bytes_per_row = descriptor.width as usize * bytes_per_pixel;
            let data_bytes = data.as_bytes();

            // Make sure the data size matches what we expect
            let expected_size =
                bytes_per_row * descriptor.height as usize * descriptor.depth as usize;
            if data_bytes.len() < expected_size {
                return Err(anyhow!(
                    "Texture data size mismatch: got {} bytes, expected at least {} bytes",
                    data_bytes.len(),
                    expected_size
                ));
            }

            // Write the texture data using the immutable queue reference
            queue.write_texture(
                wgpu::ImageCopyTexture {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                data_bytes,
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row as u32),
                    rows_per_image: Some(descriptor.height),
                },
                wgpu::Extent3d {
                    width: descriptor.width,
                    height: descriptor.height,
                    depth_or_array_layers: descriptor.depth,
                },
            );
        }

        // Store the texture resource
        let id = self.next_texture_id;
        self.next_texture_id += 1;

        self.textures.insert(
            id,
            TextureResource {
                texture,
                view,
                format,
                width: descriptor.width,
                height: descriptor.height,
                depth: descriptor.depth,
            },
        );

        Ok(id)
    }

    fn update_texture(
        &mut self,
        texture_id: u64,
        x_offset: u32,
        y_offset: u32,
        z_offset: u32,
        width: u32,
        height: u32,
        depth: u32,
        data: ImageData<'_>,
    ) -> Result<()> {
        // Ensure device/queue initialized FIRST (mutable borrow of self ends here)
        futures::executor::block_on(self.ensure_device_queue_initialized())?;

        // Now borrow queue immutably
        let queue = self
            .queue
            .as_ref()
            .ok_or_else(|| anyhow!("Queue not initialized after ensuring initialization"))?;

        // Borrow textures immutably
        let resource = self
            .textures
            .get(&texture_id)
            .ok_or_else(|| anyhow!("Texture not found: {}", texture_id))?;

        // Perform calculations using resource info
        let bytes_per_pixel = match resource.format {
            wgpu::TextureFormat::R8Unorm => 1,
            wgpu::TextureFormat::Rg8Unorm => 2,
            _ => 4, // Default to 4 bytes per pixel for other formats
        };
        let bytes_per_row = width as usize * bytes_per_pixel;

        // Make sure the data size matches what we expect
        let expected_size = bytes_per_row * height as usize * depth as usize;
        if data.as_bytes().len() < expected_size {
            return Err(anyhow!(
                "Texture data size mismatch: got {} bytes, expected at least {} bytes",
                data.as_bytes().len(),
                expected_size
            ));
        }

        // Prepare copy parameters
        let copy_target = wgpu::ImageCopyTexture {
            texture: &resource.texture, // Borrow resource.texture here
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: x_offset,
                y: y_offset,
                z: z_offset,
            },
            aspect: wgpu::TextureAspect::All,
        };
        let copy_layout = wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(bytes_per_row as u32),
            rows_per_image: Some(height),
        };
        let copy_size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: depth,
        };

        // Update the texture data using the immutable queue reference
        // Both queue and resource.texture are borrowed immutably here, which is fine.
        queue.write_texture(copy_target, data.as_bytes(), copy_layout, copy_size);

        Ok(())
    }

    fn create_sampler(&mut self, descriptor: &SamplerDescriptor) -> Result<u64> {
        // Ensure device/queue first
        futures::executor::block_on(self.ensure_device_queue_initialized())?;
        let device = self
            .device
            .as_ref()
            .ok_or_else(|| anyhow!("Device not initialized"))?;

        // Now create sampler
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: None,
            address_mode_u: to_wgpu_address_mode(descriptor.address_mode_u),
            address_mode_v: to_wgpu_address_mode(descriptor.address_mode_v),
            address_mode_w: to_wgpu_address_mode(descriptor.address_mode_w),
            mag_filter: to_wgpu_filter_mode(descriptor.mag_filter),
            min_filter: to_wgpu_filter_mode(descriptor.min_filter),
            mipmap_filter: to_wgpu_filter_mode(descriptor.mipmap_filter),
            lod_min_clamp: 0.0,
            lod_max_clamp: 100.0,
            compare: None,
            anisotropy_clamp: descriptor.max_anisotropy as u16,
            border_color: None,
        });

        let id = self.next_sampler_id;
        self.next_sampler_id += 1;

        self.samplers.insert(id, sampler);

        Ok(id)
    }

    fn destroy_texture(&mut self, texture_id: u64) -> Result<()> {
        self.textures.remove(&texture_id);
        // Remove any bindings to this texture
        self.bound_textures.retain(|_, &mut tid| tid != texture_id);
        Ok(())
    }

    fn destroy_sampler(&mut self, sampler_id: u64) -> Result<()> {
        self.samplers.remove(&sampler_id);
        Ok(())
    }

    fn name(&self) -> &str {
        "wgpu"
    }
}

// Implement marker traits for WASM
#[cfg(target_arch = "wasm32")]
unsafe impl Send for WgpuBackend {}

#[cfg(target_arch = "wasm32")]
unsafe impl Sync for WgpuBackend {}

