use io::Write;
use std::{
    fs,
    io::{self, ErrorKind},
    time::Duration,
};

use serialport::{SerialPort, SerialPortInfo, SerialPortType::UsbPort};

const FILE_PATH: &str = "../telemetry.csv";

fn main() -> Result<(), io::Error> {
    let ports = serialport::available_ports().unwrap();
    let port = get_connected_port(ports);
    if let Some(mut port) = port {
        loop {
            let mut buf = [0u8; 128];

            let length = match port.read(&mut buf) {
                Ok(l) => l,
                Err(e) => {
                    if e.kind() == ErrorKind::TimedOut {
                        continue;
                    }

                    eprintln!(
                        "There was an error getting the length of the message: {}",
                        e
                    );
                    0
                }
            };

            let data = str::from_utf8(&buf[..length]).unwrap();
            println!("{}", data);
            write_file(data)?;
        }
    }

    eprintln!("Error getting port");
    Ok(())
}

fn write_file(content: &str) -> Result<(), io::Error> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .read(true)
        .open(FILE_PATH)?;
    writeln!(file, "{}", content)?;
    Ok(())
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
