use std::thread; //multi-threading for Rust

#[path = "ui/ui.rs"]
mod ui;
mod serial;

fn main() -> iced::Result {
    // Add necessary logic in the background w multithreading so it doesn't block the UI
    thread::spawn(|| {
        serial::listen("COM3");
    });

    // Run the UI on the main thread (no semicolon in Rust so it returns iced::Result)
    ui::run()
}