use heapless::{String, format};
use log::error;

use crate::telemetry::{barometric_data::BarometricData, inertial_data::InertialData};

unsafe impl bytemuck::NoUninit for Telemetry {}
unsafe impl bytemuck::Zeroable for Telemetry {}
unsafe impl bytemuck::AnyBitPattern for Telemetry {}

#[derive(Debug, Clone, Copy)]
pub struct Telemetry {
    pub inertial_data: InertialData,
    pub barometric_data: BarometricData,
}

impl Telemetry {
    pub fn as_bytes(&mut self) -> &[u8] {
        self.barometric_data.round();
        bytemuck::bytes_of(self)
    }

    pub fn from_bytes(self_as_bytes: &[u8]) -> Option<Self> {
        match bytemuck::try_from_bytes(self_as_bytes) {
            Ok(r#struct) => Some(*r#struct),
            Err(e) => {
                error!("Radio -> Failed to get telemetry data from bytes: {}", e);
                None
            }
        }
    }

    pub fn as_str(&self) -> String<160> {
        format!(
            160;
            "{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.inertial_data.acceleration_x_ms2,
            self.inertial_data.acceleration_y_ms2,
            self.inertial_data.acceleration_z_ms2,
            self.inertial_data.angular_velocity_x_deg_per_s,
            self.inertial_data.angular_velocity_y_deg_per_s,
            self.inertial_data.angular_velocity_z_deg_per_s,
            self.inertial_data.g_force_x,
            self.inertial_data.g_force_y,
            self.inertial_data.g_force_z,
            self.barometric_data.altitude_m,
            self.barometric_data.pressure_hpa,
            self.barometric_data.qfe_hpa,
            self.barometric_data.temperature_c
        )
        .unwrap()
    }
}
