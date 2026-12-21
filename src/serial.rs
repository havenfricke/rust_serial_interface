use serialport;
use std::io::{ Read, Write };
use std::time::Duration;

pub fn listen() {
    // set mutability for runtime port changes
    let mut port = serialport::new("COM3", 9600)
        .timeout(Duration::from_millis(100))
        .open()
        .expect("Failed to open port. Try closing any programs that use devices connected to USB.");

    port.write(b"Hello").expect("Write failed");

    // create a memory buffer for incoming data
    let mut buffer = [0, 32];

    // &mut - a unique reference, not just "writable". 
    // Guarantees no other part of your program is reading or writing that memory at the same time
    // Placing an & before a value to create a reference to that value, allowing you to borrow it without taking ownership.
    if let Ok(bytes_read) = port.read(&mut buffer) {
        println!("Received: {:?}", &buffer[..bytes_read])
    }
}