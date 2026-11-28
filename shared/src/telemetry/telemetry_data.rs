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
}
