use crate::telemetry::{barometric_data::BarometricData, inertial_data::InertialData};

#[derive(Debug, Default)]
pub struct Telemetry {
    pub inertial_data: Option<InertialData>,
    pub barometric_data: Option<BarometricData>,
}
