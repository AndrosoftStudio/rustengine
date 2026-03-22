mod engine;
pub mod math;
pub mod geometry;
pub mod texture;
pub mod light;
pub mod ecs;
pub mod model;
pub mod renderer;

use engine::EngineApp;
use winit::event_loop::{ControlFlow, EventLoop};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    log::info!("Starting 3D Engine...");

    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = EngineApp::new();
    event_loop.run_app(&mut app)?;

    Ok(())
}
