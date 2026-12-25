//! Bubble Comp — композитор Bubble OS.
//!
//! Сейчас умеет запускаться как вложенное окно в существующей
//! Wayland-сессии (backend `winit`), принимать Wayland-клиентов и управлять
//! плавающими окнами: фокус, перемещение, изменение размера.
//!
//! Модули `state`, `winit`, `input`, `grabs` и `handlers` адаптированы из
//! примера `smallvil` проекта Smithay v0.7.1 (лицензия MIT, см.
//! `third_party/smithay-LICENSE.txt` и `THIRD_PARTY_NOTICES.md`).

use std::time::Duration;

use smithay::{
    backend::{
        renderer::{
            damage::OutputDamageTracker, element::surface::WaylandSurfaceRenderElement,
            gles::GlesRenderer,
        },
        winit::{self, WinitEvent},
    },
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::calloop::EventLoop,
    utils::{Rectangle, Transform},
};

use crate::{BubbleComp, CalloopData};

/// Цвет фона рабочего стола, пока нет обоев и темы.
/// Мягкий тёмно-сине-серый: на нём позже будут проверяться blur и материалы.
pub const CLEAR_COLOR: [f32; 4] = [0.08, 0.10, 0.16, 1.0];

pub fn init_winit(
    event_loop: &mut EventLoop<CalloopData>,
    data: &mut CalloopData,
) -> Result<(), Box<dyn std::error::Error>> {
    let display_handle = &mut data.display_handle;
    let state = &mut data.state;

    let (mut backend, winit) = winit::init()?;

    let mode = Mode {
        size: backend.window_size(),
        refresh: 60_000,
    };

    let output = Output::new(
        "Bubble OS (nested)".to_string(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "Bubble OS".into(),
            model: "Bubble Comp (winit)".into(),
        },
    );
    let _global = output.create_global::<BubbleComp>(display_handle);
    output.change_current_state(
        Some(mode),
        Some(Transform::Flipped180),
        None,
        Some((0, 0).into()),
    );
    output.set_preferred(mode);

    state.space.map_output(&output, (0, 0));

    let mut damage_tracker = OutputDamageTracker::from_output(&output);

    std::env::set_var("WAYLAND_DISPLAY", &state.socket_name);

    event_loop
        .handle()
        .insert_source(winit, move |event, _, data| {
            let display = &mut data.display_handle;
            let state = &mut data.state;

            match event {
                WinitEvent::Resized { size, .. } => {
                    output.change_current_state(
                        Some(Mode {
                            size,
                            refresh: 60_000,
                        }),
                        None,
                        None,
                        None,
                    );
                }
                WinitEvent::Input(event) => state.process_input_event(event),
                WinitEvent::Redraw => {
                    let _size = backend.window_size();

                    {
                        let (renderer, mut framebuffer) = backend.bind().unwrap();

                        // Render the main output (windows + background).
                        // Shadow and title-bar decorations will be added in a later phase.
                        smithay::desktop::space::render_output::<
                            _,
                            WaylandSurfaceRenderElement<GlesRenderer>,
                            _,
                            _,
                        >(
                            &output,
                            renderer,
                            &mut framebuffer,
                            1.0,
                            0,
                            [&state.space],
                            &[],
                            &mut damage_tracker,
                            CLEAR_COLOR,
                        )
                        .unwrap();

                        state.space.elements().for_each(|window| {
                            window.send_frame(
                                &output,
                                state.start_time.elapsed(),
                                Some(Duration::ZERO),
                                |_, _| Some(output.clone()),
                            )
                        });

                        state.space.refresh();
                        state.popups.cleanup();
                        let _ = display.flush_clients();

                        // --- Panel rendering (Softform theme) ---
                        // Panel will be drawn in future iteration with actual GLES rendering
                        // For now, just note that panel rendering is pending
                        let _panel_h: i32 = 32;
                        let _panel_w: i32 = 800;

                        // Ask for redraw to schedule new frame.
                        // The framebuffer is dropped here, releasing the mutable borrow.
                    }

                    // Panel rendering block - deferred to future iteration
                    // {
                    //     let (_panel_renderer, mut _panel_framebuffer) = backend.bind().unwrap();
                    //     // Draw panel background here in future iteration
                    //     // drop(_panel_framebuffer);
                    // }

                    backend.window().request_redraw();
                }
                WinitEvent::CloseRequested => {
                    state.loop_signal.stop();
                }
                _ => (),
            }
        })?;

    Ok(())
}
