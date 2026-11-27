use log::error;

#[derive(Debug, Clone, Copy)]
pub struct InertialData {
    pub acceleration_x_ms2: f32,
    pub acceleration_y_ms2: f32,
    pub acceleration_z_ms2: f32,

    pub angular_velocity_x_deg_per_s: f32,
    pub angular_velocity_y_deg_per_s: f32,
    pub angular_velocity_z_deg_per_s: f32,

    pub g_force_x: f32,
    pub g_force_y: f32,
    pub g_force_z: f32,
}
unsafe impl bytemuck::NoUninit for InertialData {}
unsafe impl bytemuck::Zeroable for InertialData {}
unsafe impl bytemuck::AnyBitPattern for InertialData {}

impl InertialData {
    pub fn as_bytes(&self) -> &[u8] {
        bytemuck::bytes_of(self)
    }

    pub fn from_bytes(self_as_bytes: &[u8]) -> Option<InertialData> {
        match bytemuck::try_from_bytes(self_as_bytes) {
            Ok(r#struct) => Some(*r#struct),
            Err(e) => {
                error!("Radio -> Failed to get inertial data from bytes: {}", e);
                None
            }
        }
    }
}
