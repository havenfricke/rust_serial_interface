use std::thread; //multi-threading for Rust

mod ui;
mod serial;

fn main() -> iced::Result {
    // 1. Run the serial listener in the background so it doesn't block the UI
    thread::spawn(|| {
        serial::listen();
    });

    // 2. Run the UI on the main thread (no semicolon so it returns iced::Result)
    ui::run()
}