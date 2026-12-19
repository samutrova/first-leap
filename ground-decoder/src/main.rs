use io::Write;
use shared_std::telemetry::telemetry_data::Telemetry;
use std::{
    fs::{self, File},
    io::{self, BufReader, ErrorKind, Read},
};

use crate::port::get_connected_port;

mod port;

const FILE_PATH: &str = "../telemetry.csv";

fn main() -> Result<(), io::Error> {
    let ports = serialport::available_ports().unwrap();
    let port = get_connected_port(ports);

    if let Some(mut port) = port {
        let mut buf = [0; 128];
        loop {
            let length = match port.read(&mut buf) {
                Ok(l) => l,
                Err(e) => {
                    if e.kind() == ErrorKind::TimedOut {
                        continue;
                    }
                    eprintln!("ERROR - Failed to get message length: {}", e);
                    0
                }
            };

            match Telemetry::from_bytes(&buf[..length]) {
                Ok(telemetry) => {
                    println!("{:#?}", telemetry);
                    // write_file(telemetry)?;
                }
                Err(e) => eprintln!("ERROR - Failed to get telemetry data from bytes: {}", e),
            }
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
    write!(file, "{}", content)
}
