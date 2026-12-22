#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod desktop;

#[cfg(windows)]
fn main() {
    match desktop::run() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            use windows::{
                core::{w, HSTRING},
                Win32::UI::WindowsAndMessaging::*,
            };
            let message=format!("Vale could not start. Install or update Microsoft Edge WebView2 Runtime and try again.\n\n{error}");
            unsafe {
                MessageBoxW(
                    None,
                    &HSTRING::from(message),
                    w!("Vale"),
                    MB_OK | MB_ICONERROR,
                );
            }
            std::process::exit(1);
        }
    }
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Vale requires Windows 10/11 and WebView2. See README.md for headless tests.");
}
