use embassy_time::Timer;
use esp_hal::gpio::AnyPin;
use esp_hal::i2c::master::AnyI2c;
use shared::DELAY;
use shared::round::MyRound;
use shared::telemetry::inertial_data::InertialData;

use crate::firmware::imu::{IMUData, Imu};

use crate::IMU_CHANNEL;

#[embassy_executor::task]
pub async fn imu(mut sda: AnyPin<'static>, mut scl: AnyPin<'static>, mut i2c_bus: AnyI2c<'static>) {
    let mut imu = Imu::init(sda.reborrow(), scl.reborrow(), i2c_bus.reborrow()).await;

    let telemetry_sender = IMU_CHANNEL.sender();

    loop {
        if let Some(ref mut imu) = imu {
            if let Some(data) = imu.get_data().await {
                let raw_data = IMUData {
                    accelerometer_x: data.accelerometer_x,
                    accelerometer_y: data.accelerometer_y,
                    accelerometer_z: data.accelerometer_z,

                    gyroscope_x: data.gyroscope_x,
                    gyroscope_y: data.gyroscope_y,
                    gyroscope_z: data.gyroscope_z,
                };
                telemetry_sender.send(raw_data.into_units()).await;
            }
        } else {
            imu = Imu::init(sda.reborrow(), scl.reborrow(), i2c_bus.reborrow()).await;
        }

        Timer::after_millis(DELAY).await;
    }
}

impl IMUData {
    pub fn into_units(self) -> InertialData {
        InertialData {
            acceleration_x_ms2: Self::to_acceleration_ms2(self.accelerometer_x),
            acceleration_y_ms2: Self::to_acceleration_ms2(self.accelerometer_y),
            acceleration_z_ms2: Self::to_acceleration_ms2(self.accelerometer_z),

            angular_velocity_x_deg_per_s: MyRound::roundf(self.gyroscope_x, 1),
            angular_velocity_y_deg_per_s: MyRound::roundf(self.gyroscope_y, 1),
            angular_velocity_z_deg_per_s: MyRound::roundf(self.gyroscope_z, 1),

            g_force_x: MyRound::roundf(self.accelerometer_x, 1),
            g_force_y: MyRound::roundf(self.accelerometer_y, 1),
            g_force_z: MyRound::roundf(self.accelerometer_z, 1),
        }
    }

    fn to_acceleration_ms2(value: f32) -> f32 {
        const GRAVITY: f32 = 9.80665;
        MyRound::roundf(value * GRAVITY, 1)
    }
}
