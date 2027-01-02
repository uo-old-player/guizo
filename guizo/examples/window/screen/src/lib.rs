// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The part of the program that is in Rust: a window of `winit`, and `wgpu` to paint triangles in it. What it gives
//! to the program in Guizo takes numbers and slices, since the two compilers lay out nothing else alike.

use std::sync::Arc;
use std::time::Duration;

use wgpu::util::DeviceExt;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::platform::pump_events::{EventLoopExtPumpEvents, PumpStatus};
use winit::window::{Window, WindowId};

const PICTURE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const SHADER: &str = "
struct Corner { @builtin(position) at: vec4f, @location(0) color: vec3f }

@vertex fn corner(@location(0) at: vec2f, @location(1) color: vec3f) -> Corner {
    return Corner(vec4f(at, 0.0, 1.0), color);
}

@fragment fn paint(corner: Corner) -> @location(0) vec4f {
    return vec4f(corner.color, 1.0);
}
";

struct Gpu {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    to_window: wgpu::RenderPipeline,
    to_picture: wgpu::RenderPipeline,
    adapter: String,
}

struct App {
    title: String,
    size: (u32, u32),
    gpu: Option<Gpu>,
    mouse: (f32, f32),
    closed: bool,
}

/// A window, and the graphics card that paints in it.
pub struct Screen {
    events: EventLoop<()>,
    app: App,
    corners: Vec<f32>,
}

fn pipeline(device: &wgpu::Device, shader: &wgpu::ShaderModule, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("corner"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 20,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x3],
            })],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("paint"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

impl Gpu {
    fn open(window: Arc<Window>) -> Result<Gpu, Box<dyn std::error::Error>> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance.create_surface(Arc::clone(&window))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("the graphics card can't paint in this window")?;
        config.format = config.format.remove_srgb_suffix();
        surface.configure(&device, &config);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let to_window = pipeline(&device, &shader, config.format);
        let to_picture = pipeline(&device, &shader, PICTURE);
        Ok(Gpu { window, surface, config, device, queue, to_window, to_picture, adapter: adapter.get_info().name })
    }

    /// Paints the triangles over black.
    fn paint(&self, view: &wgpu::TextureView, pipeline: &wgpu::RenderPipeline, corners: &[f32]) -> wgpu::CommandEncoder {
        let data = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(corners),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_vertex_buffer(0, data.slice(..));
        pass.draw(0..(corners.len() / 5) as u32, 0..1);
        drop(pass);
        encoder
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let wanted = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(PhysicalSize::new(self.size.0, self.size.1));
        let opened = events.create_window(wanted).map_err(Into::into).and_then(|it| Gpu::open(Arc::new(it)));
        match opened {
            Ok(gpu) => self.gpu = Some(gpu),
            Err(why) => {
                eprintln!("no window: {why}");
                self.closed = true;
            }
        }
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => self.closed = true,
            WindowEvent::CursorMoved { position, .. } => {
                let (width, height) = self.size;
                self.mouse = (
                    (position.x / f64::from(width) * 2.0 - 1.0) as f32,
                    (1.0 - position.y / f64::from(height) * 2.0) as f32,
                );
            }
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                self.size = (size.width, size.height);
                if let Some(gpu) = &mut self.gpu {
                    (gpu.config.width, gpu.config.height) = self.size;
                    gpu.surface.configure(&gpu.device, &gpu.config);
                }
            }
            _ => {}
        }
    }
}

impl Screen {
    /// Opens a window. If there is none to open, `step` says that it is closed.
    pub fn open(title: &str, width: u32, height: u32) -> Screen {
        let events = EventLoop::new().expect("this program needs a display");
        let app = App {
            title: title.to_owned(),
            size: (width, height),
            gpu: None,
            mouse: (0.0, 0.0),
            closed: false,
        };
        Screen { events, app, corners: Vec::new() }
    }

    /// Takes in what the user did since the last time, and says whether the window is still open.
    pub fn step(&mut self) -> bool {
        let status = self.events.pump_app_events(Some(Duration::ZERO), &mut self.app);
        !self.app.closed && !matches!(status, PumpStatus::Exit(_))
    }

    pub fn width(&self) -> u32 {
        self.app.size.0
    }

    pub fn height(&self) -> u32 {
        self.app.size.1
    }

    /// Where the mouse is, from -1 at the left to 1 at the right.
    pub fn mouse_x(&self) -> f32 {
        self.app.mouse.0
    }

    /// Where the mouse is, from -1 at the bottom to 1 at the top.
    pub fn mouse_y(&self) -> f32 {
        self.app.mouse.1
    }

    /// Paints triangles. Each corner is five numbers: x and y from -1 to 1, then red, green and blue from 0 to 1.
    pub fn paint(&mut self, corners: &[f32]) {
        let Some(gpu) = &self.app.gpu else { return };
        self.corners = corners.to_vec();
        match gpu.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                let encoder = gpu.paint(&frame.texture.create_view(&Default::default()), &gpu.to_window, corners);
                gpu.queue.submit([encoder.finish()]);
                gpu.window.pre_present_notify();
                gpu.queue.present(frame);
            }
            wgpu::CurrentSurfaceTexture::Outdated => gpu.surface.configure(&gpu.device, &gpu.config),
            wgpu::CurrentSurfaceTexture::Lost => self.app.closed = true,
            _ => {}
        }
    }

    /// The last picture, painted again where the program can read it: red, green, blue and alpha of each pixel, a
    /// row after the other. `false` if there is none, or if `pixels` has another size.
    pub fn picture(&self, pixels: &mut [u8]) -> bool {
        let Some(gpu) = &self.app.gpu else { return false };
        let size = wgpu::Extent3d { width: self.width(), height: self.height(), depth_or_array_layers: 1 };
        let row = 4 * size.width;
        if pixels.len() != (row * size.height) as usize {
            return false;
        }

        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: PICTURE,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(padded * size.height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = gpu.paint(&texture.create_view(&Default::default()), &gpu.to_picture, &self.corners);
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(size.height),
                },
            },
            size,
        );
        gpu.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        if gpu.device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
            return false;
        }
        let Ok(read) = buffer.slice(..).get_mapped_range() else { return false };
        for (to, from) in pixels.chunks_exact_mut(row as usize).zip(read.chunks_exact(padded as usize)) {
            to.copy_from_slice(&from[..row as usize]);
        }
        true
    }

    /// Writes the name of the graphics card.
    pub fn print_adapter(&self) {
        if let Some(gpu) = &self.app.gpu {
            eprintln!("painting with {}", gpu.adapter);
        }
    }
}
