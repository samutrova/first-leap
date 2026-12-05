use crate::round::MyRound;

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

impl InertialData {
    pub fn round(&mut self) {
        self.acceleration_x_ms2 = MyRound::roundf(self.acceleration_x_ms2, 1);
        self.acceleration_y_ms2 = MyRound::roundf(self.acceleration_y_ms2, 1);
        self.acceleration_z_ms2 = MyRound::roundf(self.acceleration_z_ms2, 1);

        self.angular_velocity_x_deg_per_s = MyRound::roundf(self.angular_velocity_x_deg_per_s, 1);
        self.angular_velocity_y_deg_per_s = MyRound::roundf(self.angular_velocity_y_deg_per_s, 1);
        self.angular_velocity_z_deg_per_s = MyRound::roundf(self.angular_velocity_z_deg_per_s, 1);

        self.g_force_x = MyRound::roundf(self.g_force_x, 1);
        self.g_force_y = MyRound::roundf(self.g_force_y, 1);
        self.g_force_z = MyRound::roundf(self.g_force_z, 1);
    }
}
