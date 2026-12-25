use std::io::{Read, Write};
use std::time::Duration;


pub fn listen(port: &str) {
    list_ports();
    let mut port = serialport::new(port, 9600)
        .timeout(Duration::from_millis(100))
        .open()
        .expect("Failed to open COM3");

    println!("Connected to COM3");

    port.write_all(b"Hello").expect("Write failed");

    let mut buffer = [0u8; 32];

    loop {
        if let Ok(n) = port.read(&mut buffer) {
            println!("Received: {:?}", &buffer[..n]);
        }
    }
}

pub fn list_ports() {
    let ports = serialport::available_ports().expect("Failed to list ports");

    println!("Found {} port(s)", ports.len());

    for port in ports {
        println!("{} - {:?}", port.port_name, port.port_type);
    }
}