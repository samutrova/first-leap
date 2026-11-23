use log::error;

use crate::round::MyRound;

#[derive(Debug, Clone, Copy)]
pub struct BarometricData {
    pub altitude_m: f32,
    pub pressure_hpa: f32,
    pub qfe_hpa: f32,
    pub temperature_c: f32,
}
unsafe impl bytemuck::NoUninit for BarometricData {}
unsafe impl bytemuck::Zeroable for BarometricData {}
unsafe impl bytemuck::AnyBitPattern for BarometricData {}

impl BarometricData {
    pub fn round(&mut self) {
        self.altitude_m = MyRound::roundf(self.altitude_m, 1);
        self.pressure_hpa = MyRound::roundf(self.pressure_hpa, 2);
        self.qfe_hpa = MyRound::roundf(self.qfe_hpa, 2);
        self.temperature_c = MyRound::roundf(self.temperature_c, 1);
    }

    pub fn as_bytes(&mut self) -> &[u8] {
        self.round();
        bytemuck::bytes_of(self)
    }

    pub fn from_bytes(self_as_bytes: &[u8]) -> Option<BarometricData> {
        match bytemuck::try_from_bytes(self_as_bytes) {
            Ok(r#struct) => Some(*r#struct),
            Err(e) => {
                error!("Radio -> Failed to get barometric data from bytes: {}", e);
                None
            }
        }
    }
}
