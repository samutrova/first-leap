use crate::BAROMETER_CHANNEL;
use crate::firmware::radio::Radio;
use embassy_time::Timer;
use shared::DELAY;
use shared::radio::RadioInitArguments;
use shared::telemetry::telemetry_data::Telemetry;

use crate::IMU_CHANNEL;

#[embassy_executor::task]
pub async fn radio(mut arguments: RadioInitArguments<'static>) {
    let mut radio = Radio::init(arguments.reborrow()).await;

    let imu_receiver = IMU_CHANNEL.receiver();
    let barometer_receiver = BAROMETER_CHANNEL.receiver();

    let mut imu_first = true;
    loop {
        if let Some(ref mut radio) = radio {
            let inertial_data = imu_receiver.receive().await;
            let barometric_data = barometer_receiver.receive().await;

            let telemetry = Telemetry {
                // Initialised here [1]
                inertial_data: Some(inertial_data),
                // Initialised here [2]
                barometric_data: Some(barometric_data),
            };

            if imu_first {
                radio
                    // Safe .unwrap() because we initialised it before [1]
                    .transmit(telemetry.inertial_data.unwrap().as_bytes())
                    .await;
            } else {
                radio
                    // Safe .unwrap() because we initialised it before [2]
                    .transmit(telemetry.barometric_data.unwrap().as_bytes())
                    .await
            }
            imu_first = !imu_first;
        } else {
            drop(radio);
            radio = Radio::init(arguments.reborrow()).await;
        }

        Timer::after_millis(DELAY).await;
    }
}
