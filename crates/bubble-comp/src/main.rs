//! Bubble Comp — композитор Bubble OS.
//!
//! Сейчас умеет запускаться как вложенное окно в существующей
//! Wayland-сессии (backend `winit`), принимать Wayland-клиентов и управлять
//! плавающими окнами: фокус, перемещение, изменение размера.
//!
//! Модули `state`, `winit`, `input`, `grabs` и `handlers` адаптированы из
//! примера `smallvil` проекта Smithay v0.7.1 (лицензия MIT, см.
//! `third_party/smithay-LICENSE.txt` и `THIRD_PARTY_NOTICES.md`).

mod decorations;
mod grabs;
mod handlers;
mod input;
mod panel;
mod settings;
mod state;
mod winit;

use smithay::reexports::{
    calloop::EventLoop,
    wayland_server::{Display, DisplayHandle},
};
use tracing::info;

pub use state::BubbleComp;
pub use settings::{CpuUsage, CpuStats, CpuHistory, read_cpu_stats, compute_cpu_usage};

/// Данные, которые calloop передаёт в каждый callback события.
pub struct CalloopData {
    state: BubbleComp,
    display_handle: DisplayHandle,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let mut event_loop: EventLoop<CalloopData> = EventLoop::try_new()?;

    let display: Display<BubbleComp> = Display::new()?;
    let display_handle = display.handle();
    let state = BubbleComp::new(&mut event_loop, display);

    let mut data = CalloopData {
        state,
        display_handle,
    };

    crate::winit::init_winit(&mut event_loop, &mut data)?;

    info!(
        socket = %data.state.socket_name.to_string_lossy(),
        "Bubble Comp готов. Клиенты подключаются по этому Wayland-сокету"
    );

    // Необязательная команда, которую нужно запустить внутри новой сессии:
    //   bubble-comp --command firefox
    //   bubble-comp --command foot -e top
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("-c") | Some("--command") => match args.next() {
            Some(program) => {
                let program_args: Vec<String> = args.collect();
                info!(%program, ?program_args, "запускаю клиента внутри Bubble Comp");
                std::process::Command::new(&program)
                    .args(&program_args)
                    .spawn()?;
            }
            None => {
                eprintln!("использование: bubble-comp [--command <программа> [аргументы...]]");
            }
        },
        Some("-h") | Some("--help") => {
            println!("bubble-comp — вложенный Wayland-композитор Bubble OS");
            println!("использование: bubble-comp [--command <программа> [аргументы...]]");
            println!();
            println!("Переменные окружения:");
            println!("  RUST_LOG      фильтр логов tracing (например, info,bubble_comp=debug)");
            println!("  WAYLAND_DISPLAY  сокет родительской Wayland-сессии (для режима winit)");
            return Ok(());
        }
        Some(other) => {
            return Err(format!("неизвестный аргумент: {other} (см. --help)").into());
        }
        None => {}
    }

    event_loop.run(None, &mut data, move |_| {
        // Колбэк вызывается при каждом пробуждении event loop.
    })?;

    Ok(())
}

fn init_tracing() {
    if let Ok(filter) = tracing_subscriber::EnvFilter::try_from_default_env() {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    } else {
        tracing_subscriber::fmt().init();
    }
}
