mod app;
mod ui;

use anyhow::Result;
use app::Application;
use winit::event_loop::{ControlFlow, EventLoop};

fn main() -> Result<()> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut application = Application::default();
    event_loop.run_app(&mut application)?;
    Ok(())
}
