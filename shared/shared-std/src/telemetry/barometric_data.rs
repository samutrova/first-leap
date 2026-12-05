use crate::round::MyRound;

#[derive(Debug, Clone, Copy)]
pub struct BarometricData {
    pub altitude_m: f32,
    pub pressure_hpa: f32,
    pub qfe_hpa: f32,
    pub temperature_c: f32,
}

impl BarometricData {
    pub fn round(&mut self) {
        self.altitude_m = MyRound::roundf(self.altitude_m, 1);
        self.pressure_hpa = MyRound::roundf(self.pressure_hpa, 2);
        self.qfe_hpa = MyRound::roundf(self.qfe_hpa, 2);
        self.temperature_c = MyRound::roundf(self.temperature_c, 1);
    }
}
