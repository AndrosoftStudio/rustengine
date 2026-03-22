use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{WindowEvent, KeyEvent, ElementState};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};
use crate::renderer::Renderer;
use std::collections::HashSet;

pub struct EngineApp {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    keys_pressed: HashSet<KeyCode>,
}

impl EngineApp {
    pub fn new() -> Self {
        Self {
            window: None,
            renderer: None,
            keys_pressed: HashSet::new(),
        }
    }
}

impl ApplicationHandler for EngineApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window_attributes = Window::default_attributes()
                .with_title("Rust 3D Engine")
                .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0));
            
            let window = Arc::new(event_loop.create_window(window_attributes).unwrap());
            self.window = Some(window.clone());
            
            // Initialize the Renderer
            let renderer = pollster::block_on(Renderer::new(window));
            self.renderer = Some(renderer);
            
            log::info!("Window and Renderer created");
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let window = match self.window.as_ref() {
            Some(w) if w.id() == window_id => w,
            _ => return,
        };

        match event {
            WindowEvent::CloseRequested => {
                log::info!("Close requested");
                event_loop.exit();
            }
            WindowEvent::Resized(physical_size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(physical_size);
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(keycode),
                        state,
                        ..
                    },
                ..
            } => {
                if state == ElementState::Pressed {
                    self.keys_pressed.insert(keycode);
                } else {
                    self.keys_pressed.remove(&keycode);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = self.renderer.as_mut() {
                    let speed = 0.05;
                    let mut dx = 0.0;
                    let mut dz = 0.0;

                    if self.keys_pressed.contains(&KeyCode::KeyW) { dz += speed; }
                    if self.keys_pressed.contains(&KeyCode::KeyS) { dz -= speed; }
                    if self.keys_pressed.contains(&KeyCode::KeyA) { dx -= speed; }
                    if self.keys_pressed.contains(&KeyCode::KeyD) { dx += speed; }

                    if dx != 0.0 || dz != 0.0 {
                        renderer.camera.process_displacement(dx, 0.0, dz);
                        // Force uniform update
                        renderer.camera_uniform.update_view_proj(&renderer.camera);
                        renderer.queue.write_buffer(
                            &renderer.camera_buffer,
                            0,
                            bytemuck::cast_slice(&[renderer.camera_uniform]),
                        );
                    }

                    match renderer.render() {
                        Ok(_) => {}
                        Err(wgpu::SurfaceError::Lost) => renderer.resize(renderer.size),
                        Err(wgpu::SurfaceError::OutOfMemory) => event_loop.exit(),
                        Err(e) => log::error!("{:?}", e),
                    }
                }
                
                // Request next frame
                window.request_redraw();
            }
            _ => {}
        }
    }
}
