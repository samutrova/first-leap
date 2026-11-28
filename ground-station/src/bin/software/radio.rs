use crate::firmware::radio::Radio;
use embassy_time::Timer;
use log::error;
use log::info;
use shared::DELAY;
use shared::radio::RadioInitArguments;

#[embassy_executor::task]
pub async fn radio(mut arguments: RadioInitArguments<'static>) {
    let mut radio = Radio::init(arguments.reborrow()).await;

    let mut buf = [0_u8; 128];

    loop {
        if let Some(ref mut radio) = radio {
            if let Some(packet) = radio.receive(&mut buf).await
                && let Some(packet) = packet.from_bytes()
            {
                info!("Inertial Data: {:?}", packet.inertial_data);
                info!("Barometric Data: {:?}\n", packet.barometric_data);
            }
        } else {
            error!("Radio -> Failed to initialize");

            drop(radio);
            radio = Radio::init(arguments.reborrow()).await;
        }

        Timer::after_millis(DELAY).await;
    }
}
