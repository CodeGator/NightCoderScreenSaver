// A screen saver has no console window.
#![windows_subsystem = "windows"]

mod about;
mod args;
mod art;
mod gpu;
mod host;
mod model;
mod options;
mod saver;
mod scene;
mod settings;
mod shot;
mod sky;
mod solo;
mod text;
mod win;

use args::Mode;
use options::Options;
use windows_sys::Win32::UI::HiDpi::*;

fn main() {
    std::panic::set_hook(Box::new(|info| {
        saver::hide_windows();
        win::error_box(&format!("FATAL ERROR!\nError: {info}"));
    }));

    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    // `/shot <seconds> <file.png> [width height]` saves one moment, to look at a change.
    if args.first().is_some_and(|a| a == "/shot") {
        return saver::report(shot::save(&args[1..]));
    }
    let mode = match args::parse(&args) {
        Ok(mode) => mode,
        Err(message) => return win::error_box(&message),
    };

    // The saver needs true pixel sizes on every monitor to cover them. The
    // dialogs are only laid out for one scale.
    let awareness = if mode == Mode::Settings {
        DPI_AWARENESS_CONTEXT_SYSTEM_AWARE
    } else {
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
    };
    // SAFETY: Takes one of the constants Windows defines.
    unsafe { SetProcessDpiAwarenessContext(awareness) };

    let options = Options::load();
    match mode {
        Mode::Settings => settings::show(&options),
        // Nothing to do if another screen saver already has the screen.
        Mode::Run => {
            if let Some(turn) = solo::claim() {
                saver::report(saver::run(&options, &turn));
            }
        }
        // There is nothing to take away at an uninstall.
        Mode::Forget => {}
        Mode::Preview(parent) => saver::report(saver::preview(&options, parent as _)),
    }
}
