use std::{collections::BTreeMap, io, time::Duration};

use serialport::{SerialPort, SerialPortInfo, SerialPortType::UsbPort};

pub fn get_connected_port(ports: Vec<SerialPortInfo>) -> Option<Box<dyn SerialPort>> {
    let mut available_ports = Vec::new();
    for port_info in ports {
        if let UsbPort(_) = port_info.port_type {
            available_ports.push(port_info.port_name);
        }
    }

    if available_ports.len() == 1 {
        return open_port(&available_ports[0]);
    } else if available_ports.len() > 1 {
        println!("Found multiple connected ports:");

        let mut map = BTreeMap::new();
        available_ports
            .iter()
            .enumerate()
            .for_each(|(index, port)| {
                map.insert(index + 1, port);
            });

        map.iter()
            .for_each(|(index, port)| println!("{}. {}", index, port));

        let mut buf = String::new();
        loop {
            match io::stdin().read_line(&mut buf) {
                Ok(_) => {
                    let key = buf.trim().parse::<usize>().unwrap_or(999);
                    if let Some(port_name) = map.get(&key) {
                        return open_port(port_name);
                    }
                }
                Err(e) => eprintln!("Error: {}", e),
            }
        }
    }

    None
}

fn open_port(port_name: &str) -> Option<Box<dyn SerialPort>> {
    let port = serialport::new(port_name, 115_200)
        .timeout(Duration::from_millis(10))
        .open();
    match port {
        Ok(port) => {
            println!("Selected port: {}", port_name);
            Some(port)
        }
        Err(e) => {
            eprintln!("Error opening port: {}", e);
            None
        }
    }
}

/*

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

*/
