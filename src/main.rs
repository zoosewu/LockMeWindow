#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]

mod app;
mod audio;
mod lock;
mod picker;
mod processes;
mod updater;

use std::ptr::null_mut;
use window_warden::{NamedEvent, Result, SingleInstance, claim_single_instance};
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

slint::include_modules!();

const INSTANCE_MUTEX: &str = r"Local\WindowWarden.SingleInstance";
const SHOW_EVENT: &str = r"Local\WindowWarden.Show";

fn main() {
    if let Err(error) = run() {
        show_error(&error.to_string());
    }
}

fn run() -> Result<()> {
    let start_minimized = std::env::args_os().any(|arg| arg == "--minimized");
    let show_event = NamedEvent::open_or_create(SHOW_EVENT)?;
    let updated = std::env::args_os().any(|arg| arg == updater::UPDATED_ARG);
    let Some(_instance) = claim_instance(updated)? else {
        if !start_minimized {
            show_event.signal()?;
        }
        return Ok(());
    };
    app::run(start_minimized, show_event)
}

/// After an update the previous version is still closing, so wait for it.
fn claim_instance(updated: bool) -> Result<Option<SingleInstance>> {
    let attempts = if updated { 100 } else { 1 };
    for attempt in 1..=attempts {
        if let Some(instance) = claim_single_instance(INSTANCE_MUTEX)? {
            return Ok(Some(instance));
        }
        if attempt < attempts {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    Ok(None)
}

fn show_error(text: &str) {
    let text: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "Window Warden".encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        )
    };
}
