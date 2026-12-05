use std::time::Duration;

use serialport::{SerialPort, SerialPortInfo, SerialPortType::UsbPort};

fn main() {
    let ports = serialport::available_ports().unwrap();
    let port = get_connected_port(ports);
    if let Some(mut port) = port {
        let mut buf = [0u8; 128];
        let length = port.read(&mut buf).unwrap();
        let data = &buf[..length];
        println!("{}", str::from_utf8(data).unwrap());
    }
}

fn get_connected_port(ports: Vec<SerialPortInfo>) -> Option<Box<dyn SerialPort>> {
    for port_info in ports {
        if let UsbPort(_) = port_info.port_type {
            let port = serialport::new(port_info.port_name.clone(), 115_200)
                .timeout(Duration::from_millis(10))
                .open();
            match port {
                Ok(port) => {
                    println!("Selected port: {}", port_info.port_name);
                    return Some(port);
                }
                Err(e) => {
                    eprintln!("Error opening port: {}", e);
                    continue;
                }
            }
        }
    }
    None
}
