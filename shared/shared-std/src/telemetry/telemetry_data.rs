use bytemuck::PodCastError;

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
        self.round();
        bytemuck::bytes_of(self)
    }

    pub fn from_bytes(self_as_bytes: &[u8]) -> Result<Self, PodCastError> {
        match bytemuck::try_from_bytes(self_as_bytes) {
            Ok(r#struct) => Ok(*r#struct),
            Err(e) => Err(e),
        }
    }

    fn round(&mut self) -> Self {
        self.inertial_data.round();
        self.barometric_data.round();
        *self
    }
}
