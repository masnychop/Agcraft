use std::sync::Arc;

use winit::{
    application::ApplicationHandler, event::WindowEvent, event_loop::{ActiveEventLoop, EventLoop}, window::{Window, WindowId}
};

const TITLE: &'static str = "Agcraft";

#[derive(Default)]
struct App {
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>
}

struct Gpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration
}

impl Gpu {
    fn new(window: Arc<Window>) -> Gpu {
        let size = window.inner_size();
        // entry point
        let instance = wgpu::Instance::new(
            wgpu::InstanceDescriptor::new_without_display_handle()
        );
        // surface to render onto
        let surface = instance.create_surface(window.clone()).unwrap();
        // handle to the physical GPU
        let adapter = pollster::block_on(instance.request_adapter(
            &wgpu::RequestAdapterOptionsBase { power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
            ..Default::default() }
        )).unwrap();

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();

        let config = surface.get_default_config(
            &adapter, 
            size.width.max(1),
            size.height.max(1)
        ).unwrap();
        surface.configure(&device, &config);

        Gpu {
            surface,
            device,
            queue,
            config
        }
    }    

    fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    fn render(&mut self) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded
                | wgpu::CurrentSurfaceTexture::Validation => return,
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return
            }
            wgpu::CurrentSurfaceTexture::Lost => panic!("SURFACE LOST") 
        };

        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let  mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(
                            wgpu::Color {
                                r: 0.4, g: 0.7, b: 1.0, a: 1.0
                            }
                        ),
                        store: wgpu::StoreOp::Store
                    }
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
        }

        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }
}


impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let window = Arc::new(
            event_loop.create_window(
                Window::default_attributes().with_title(TITLE)
            ).unwrap()
        );
        self.gpu = Some(Gpu::new(window.clone()));
        self.window = Some(window);

    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    )
    {
        let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => gpu.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                gpu.render();
                window.request_redraw();
            }
            _ => {}
        }
    }

}



fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::default();
    event_loop.run_app(&mut app);
}