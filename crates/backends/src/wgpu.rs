use anyhow::{anyhow, Result};
use std::any::Any;
use std::collections::HashMap;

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

/// WGPU-based render target
pub struct WgpuTarget {
    width: u32,
    height: u32,
    surface: wgpu::Surface,
    config: wgpu::SurfaceConfiguration,
}

impl WgpuTarget {
    fn new(
        width: u32,
        height: u32,
        surface: wgpu::Surface,
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
    ) -> Self {
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface.get_supported_formats(adapter)[0],
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
        };

        surface.configure(device, &config);

        Self {
            width,
            height,
            surface,
            config,
        }
    }

    fn get_current_texture(&self) -> Result<wgpu::SurfaceTexture> {
        self.surface
            .get_current_texture()
            .map_err(|e| anyhow!("Failed to get current texture: {:?}", e))
    }
}

impl RenderTarget for WgpuTarget {
    fn width(&self) -> u32 {
        self.width
    }

    fn height(&self) -> u32 {
        self.height
    }

    fn native_handle(&self) -> Option<Box<dyn Any>> {
        None // wgpu has no exportable native handle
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
    current_render_pass: Option<wgpu::RenderPass<'static>>,
    shaders: HashMap<u64, wgpu::ShaderModule>,
    next_shader_id: u64,
    textures: HashMap<u64, TextureResource>,
    next_texture_id: u64,
    samplers: HashMap<u64, wgpu::Sampler>,
    next_sampler_id: u64,
    bound_textures: HashMap<u32, u64>, // slot -> texture_id
}

impl WgpuBackend {
    /// Create a new WGPU backend
    pub fn new() -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::Backends::all());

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
        })
    }

    // Helper method to ensure adapter is initialized
    async fn ensure_adapter(&mut self) -> Result<&wgpu::Adapter> {
        if self.adapter.is_none() {
            let adapter = self
                .instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::default(),
                    compatible_surface: None,
                    force_fallback_adapter: false,
                })
                .await
                .ok_or_else(|| anyhow!("Failed to find an appropriate adapter"))?;

            self.adapter = Some(adapter);
        }

        Ok(self.adapter.as_ref().unwrap())
    }

    // Helper method to ensure device and queue are initialized
    async fn ensure_device_queue(&mut self) -> Result<(&wgpu::Device, &wgpu::Queue)> {
        if self.device.is_none() || self.queue.is_none() {
            let adapter = self.ensure_adapter().await?;

            let (device, queue) = adapter
                .request_device(
                    &wgpu::DeviceDescriptor {
                        features: wgpu::Features::empty(),
                        limits: wgpu::Limits::default(),
                        label: Some("GFTD Render Device"),
                    },
                    None,
                )
                .await
                .map_err(|e| anyhow!("Failed to create device: {:?}", e))?;

            self.device = Some(device);
            self.queue = Some(queue);
        }

        Ok((self.device.as_ref().unwrap(), self.queue.as_ref().unwrap()))
    }
}

impl RenderBackend for WgpuBackend {
    fn init(&mut self) -> Result<()> {
        // WGPU initialization will be done lazily
        Ok(())
    }

    fn create_window_target(&mut self, window: &dyn Any) -> Result<Box<dyn RenderTarget>> {
        // This would need to use an async runtime in practice
        // For simplicity, we're using blocking_async here
        let adapter = futures::executor::block_on(self.ensure_adapter())?;
        let (device, _) = futures::executor::block_on(self.ensure_device_queue())?;

        // Extract raw window handle from Any
        let window = match window.downcast_ref::<winit::window::Window>() {
            Some(window) => window,
            None => return Err(anyhow!("Window is not a winit Window")),
        };

        let surface = unsafe { self.instance.create_surface(window) };
        let size = window.inner_size();

        let target = WgpuTarget::new(size.width, size.height, surface, adapter, device);

        Ok(Box::new(target))
    }

    fn begin_pass(&mut self, target: &dyn RenderTarget) -> Result<()> {
        if self.current_render_pass.is_some() {
            return Err(anyhow!("A render pass is already in progress"));
        }

        let (device, _) = futures::executor::block_on(self.ensure_device_queue())?;

        let wgpu_target = match target.downcast_ref::<WgpuTarget>() {
            Some(target) => target,
            None => return Err(anyhow!("Target is not a WgpuTarget")),
        };

        let frame = wgpu_target.get_current_texture()?;
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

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
                                store: true,
                            },
                        })],
                        depth_stencil_attachment: None,
                    },
                ),
            );

            self.current_render_pass = Some(render_pass);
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
                depth,
                stencil,
            } => {
                // Clearing is done in begin_pass
                // This could be enhanced to support mid-render clears
                Ok(())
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
        }
    }

    fn flush(&mut self) -> Result<()> {
        if let Some(encoder) = self.current_encoder.take() {
            let (_, queue) = futures::executor::block_on(self.ensure_device_queue())?;

            queue.submit(std::iter::once(encoder.finish()));
        }

        Ok(())
    }

    fn resize(&mut self, target: &dyn RenderTarget, width: u32, height: u32) -> Result<()> {
        let wgpu_target = match target.downcast_ref::<WgpuTarget>() {
            Some(target) => target,
            None => return Err(anyhow!("Target is not a WgpuTarget")),
        };

        // Cast away mutability - this is safe for resizing
        let wgpu_target = unsafe { &mut *(wgpu_target as *const WgpuTarget as *mut WgpuTarget) };

        let (device, _) = futures::executor::block_on(self.ensure_device_queue())?;

        wgpu_target.width = width;
        wgpu_target.height = height;
        wgpu_target.config.width = width;
        wgpu_target.config.height = height;

        wgpu_target.surface.configure(device, &wgpu_target.config);

        Ok(())
    }

    fn create_shader(&mut self, source: &str, shader_type: ShaderType) -> Result<u64> {
        let (device, _) = futures::executor::block_on(self.ensure_device_queue())?;

        let shader_source = match shader_type {
            ShaderType::Vertex => format!("#define VERTEX_SHADER\n{}", source),
            ShaderType::Fragment => format!("#define FRAGMENT_SHADER\n{}", source),
            ShaderType::Compute => format!("#define COMPUTE_SHADER\n{}", source),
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
        let (device, queue) = futures::executor::block_on(self.ensure_device_queue())?;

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

            // Write the texture data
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
        let (_, queue) = futures::executor::block_on(self.ensure_device_queue())?;

        // Find the texture
        let resource = self
            .textures
            .get(&texture_id)
            .ok_or_else(|| anyhow!("Texture not found: {}", texture_id))?;

        // Calculate bytes per pixel
        let bytes_per_pixel = match resource.format {
            wgpu::TextureFormat::R8Unorm => 1,
            wgpu::TextureFormat::Rg8Unorm => 2,
            _ => 4, // Default to 4 bytes per pixel for other formats
        };

        let bytes_per_row = width as usize * bytes_per_pixel;
        let data_bytes = data.as_bytes();

        // Make sure the data size matches what we expect
        let expected_size = bytes_per_row * height as usize * depth as usize;
        if data_bytes.len() < expected_size {
            return Err(anyhow!(
                "Texture data size mismatch: got {} bytes, expected at least {} bytes",
                data_bytes.len(),
                expected_size
            ));
        }

        // Update the texture data
        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &resource.texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: x_offset,
                    y: y_offset,
                    z: z_offset,
                },
                aspect: wgpu::TextureAspect::All,
            },
            data_bytes,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row as u32),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: depth,
            },
        );

        Ok(())
    }

    fn create_sampler(&mut self, descriptor: &SamplerDescriptor) -> Result<u64> {
        let (device, _) = futures::executor::block_on(self.ensure_device_queue())?;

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
