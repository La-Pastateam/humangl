#![allow(
    dead_code,
    unsafe_op_in_unsafe_fn,
    unused_variables,
    clippy::too_many_arguments,
    clippy::unnecessary_wraps
)]

use anyhow::{Context, Result};
use log::*;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, ElementState, MouseScrollDelta};
use winit::event::{Event, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use app::App;
use interactions::key::*;
use utils::math::vec2;

mod animation;
mod app;
mod body;
mod interactions;
mod model;
mod parser;
mod utils;
mod vulkan;

mod matrix_stack;
mod ui;

// ── Entry Point ───────────────────────────────────────────────────────────────

struct GeneralApp {
    window: Option<Window>,
    app: Option<App>,
    minimized: bool,
    last_frame: Instant,
    state: Result<()>,
}

impl GeneralApp {
    fn init(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let window_attributes = Window::default_attributes()
            .with_title("HumanGL")
            .with_inner_size(LogicalSize::new(1024, 768));

        let window = event_loop
            .create_window(window_attributes)
            .context("Failed to create window")?;

        let app = unsafe { App::create(&window)? };

        self.window = Some(window);
        self.app = Some(app);
        Ok(())
    }

    fn fail(&mut self, elwt: &ActiveEventLoop, err: anyhow::Error) {
        self.state = Err(err);
        self.exit_app(elwt)
    }

    fn exit_app(&mut self, elwt: &ActiveEventLoop) {
        elwt.exit();
        if let Some(app) = &mut self.app {
            unsafe { app.destroy() };
        }
    }
}

impl ApplicationHandler for GeneralApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none()
            && let Err(err) = self.init(event_loop)
        {
            self.fail(event_loop, err);
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {
        if let Some(app) = &mut self.app {
            let now = Instant::now();
            app.ui_system
                .imgui
                .io_mut()
                .update_delta_time(now - self.last_frame);
            self.last_frame = now;
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(window), Some(app)) = (&self.window, &mut self.app) else {
            return;
        };

        let result = app
            .ui_system
            .platform
            .prepare_frame(app.ui_system.imgui.io_mut(), window)
            .context("Failed to prepare frame");

        match result {
            Ok(()) => window.request_redraw(),
            Err(err) => self.fail(event_loop, err),
        }
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: DeviceEvent,
    ) {
        let (Some(window), Some(app)) = (&self.window, &mut self.app) else {
            return;
        };

        match event {
            DeviceEvent::MouseMotion { delta: (x, y) } if app.camera.active => {
                // -x pour avoir une rotation de la cam du coté du drag n drop de la souris
                let del = vec2(-x as f32, y as f32);
                app.camera.add_angvel(del);
            }

            _ => {}
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let (Some(window), Some(app)) = (&self.window, &mut self.app) else {
            return;
        };

        let full_event: Event<()> = Event::WindowEvent {
            window_id,
            event: event.clone(),
        };

        app.ui_system
            .platform
            .handle_event(app.ui_system.imgui.io_mut(), window, &full_event);

        match event {
            // Render a frame if our Vulkan app is not being destroyed.
            WindowEvent::RedrawRequested if !event_loop.exiting() && !self.minimized => {
                if let Err(err) = unsafe { app.render(window) } {
                    self.fail(event_loop, err);
                }
            }
            WindowEvent::Resized(size) => {
                if size.width == 0 || size.height == 0 {
                    self.minimized = true;
                } else {
                    self.minimized = false;
                    let result = unsafe { app.recreate_swapchain(window) }
                        .context("Swapchain recreation failed");
                    if let Err(err) = result {
                        self.fail(event_loop, err);
                    }
                }
            }
            // Destroy our Vulkan app.
            WindowEvent::CloseRequested => {
                self.exit_app(event_loop);
            }

            WindowEvent::MouseWheel { delta, .. } => match delta {
                MouseScrollDelta::LineDelta(_, y) => app.camera.zoom(y),
                _ => (),
            },

            WindowEvent::MouseInput { button, state, .. } => match state {
                ElementState::Pressed => {
                    if button == winit::event::MouseButton::Right {
                        app.camera.active = true
                    }
                }
                ElementState::Released => {
                    if button == winit::event::MouseButton::Right {
                        app.camera.active = false
                    }
                }
            },

            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed
                    && !app.ui_system.imgui.io().want_capture_keyboard =>
            {
                match handle_input(event.physical_key, &mut app.data) {
                    Ok(Signal::ResetDimsAndColors) => app
                        .bodies
                        .get_current_body_mut()
                        .skeleton_mut()
                        .reset_bones(),
                    Ok(Signal::ToggleSearchModel) => {
                        app.ui_system.show_model_search = !app.ui_system.show_model_search
                    }
                    Ok(Signal::ToggleSearchAnim) => {
                        app.ui_system.show_animation_search = !app.ui_system.show_animation_search
                    }
                    Ok(Signal::ToggleSearchBone) => {
                        app.ui_system.show_bone_search = !app.ui_system.show_bone_search
                    }
                    Ok(Signal::ToggleInfo) => {
                        app.ui_system.show_help_window = !app.ui_system.show_help_window
                    }
                    Ok(Signal::ToggleUi) => app.ui_system.show_ui = !app.ui_system.show_ui,
                    Ok(Signal::Nothing) => {}
                    Ok(Signal::Exit) => {
                        self.exit_app(event_loop);
                    }
                    Err(e) => {
                        error!("Error has ocurred while operating input {e}");
                    }
                };
            }
            _ => {}
        }
    }
}

fn main() -> Result<()> {
    pretty_env_logger::init();

    let event_loop = EventLoop::new()?;
    let mut runner = GeneralApp {
        window: None,
        app: None,
        minimized: false,
        last_frame: Instant::now(),
        state: Ok(()),
    };

    event_loop.run_app(&mut runner)?;

    runner.state
}
