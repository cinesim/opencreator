mod graphics;

use anyhow::Context as _;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

#[cfg(target_os = "macos")]
use winit::platform::macos::WindowAttributesExtMacOS;

use self::graphics::GraphicsState;

#[derive(Default)]
pub struct Application {
    graphics: Option<GraphicsState>,
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.graphics.is_some() {
            return;
        }

        #[allow(unused_mut)]
        let mut attributes = Window::default_attributes()
            .with_title("OpenCreator")
            .with_visible(false)
            .with_inner_size(LogicalSize::new(1440.0, 900.0))
            .with_min_inner_size(LogicalSize::new(960.0, 640.0));

        #[cfg(target_os = "macos")]
        {
            attributes = attributes
                .with_titlebar_transparent(true)
                .with_title_hidden(true)
                .with_fullsize_content_view(true);
        }

        let result = event_loop
            .create_window(attributes)
            .context("failed to create the application window")
            .and_then(|window| pollster::block_on(GraphicsState::new(window.into())));

        match result {
            Ok(graphics) => {
                graphics.show_window();
                graphics.request_redraw();
                self.graphics = Some(graphics);
            }
            Err(error) => {
                eprintln!("OpenCreator could not start: {error:#}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(graphics) = self.graphics.as_mut() else {
            return;
        };
        if graphics.window_id() != window_id {
            return;
        }

        if graphics.handle_window_event(&event) {
            graphics.request_redraw();
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => graphics.resize(size),
            WindowEvent::ScaleFactorChanged { .. } => graphics.resize_to_window(),
            WindowEvent::RedrawRequested => {
                if let Err(error) = graphics.render() {
                    eprintln!("rendering failed: {error:#}");
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }
}
