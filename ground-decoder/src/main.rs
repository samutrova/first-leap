use shared_std::telemetry::telemetry_data::Telemetry;
use std::io::{self, Read};

use crate::{file::FileWrite, port::get_connected_port};

mod file;
mod port;

fn main() -> Result<(), io::Error> {
    let ports = serialport::available_ports().unwrap();
    let port = get_connected_port(ports);

    if let Some(mut port) = port {
        let mut file = FileWrite::new().unwrap();
        let mut buf = [0_u8; 52];
        loop {
            let _ = port
                .read_exact(&mut buf)
                .map_err(|e| eprintln!("ERROR - Failed to get message length: {}", e));

            match Telemetry::from_bytes(&buf) {
                Ok(telemetry) => {
                    file.write_file(&format!(
                        "{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        telemetry.inertial_data.acceleration_x_ms2,
                        telemetry.inertial_data.acceleration_y_ms2,
                        telemetry.inertial_data.acceleration_z_ms2,
                        telemetry.inertial_data.angular_velocity_x_deg_per_s,
                        telemetry.inertial_data.angular_velocity_y_deg_per_s,
                        telemetry.inertial_data.angular_velocity_z_deg_per_s,
                        telemetry.inertial_data.g_force_x,
                        telemetry.inertial_data.g_force_y,
                        telemetry.inertial_data.g_force_z,
                        telemetry.barometric_data.altitude_m,
                        telemetry.barometric_data.pressure_hpa,
                        telemetry.barometric_data.qfe_hpa,
                        telemetry.barometric_data.temperature_c,
                    ))?;
                }
                Err(e) => eprintln!("ERROR - Failed to get telemetry data from bytes: {}", e),
            }
        }
    }

    eprintln!("Error getting port");
    Ok(())
}
