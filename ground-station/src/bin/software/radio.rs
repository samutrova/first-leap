use embassy_time::Timer;
use esp_hal::uart::Uart;
use shared_no_std::radio::RadioInitArguments;
use shared_std::{DELAY, radio::Packet};

use crate::firmware::radio::Radio;

#[embassy_executor::task]
pub async fn radio(
    mut arguments: RadioInitArguments<'static>,
    mut serial: Uart<'static, esp_hal::Blocking>,
) {
    let mut radio = Radio::init(arguments.reborrow()).await;

    let mut buf = [0_u8; 128];

    loop {
        match radio {
            Some(ref mut radio) => {
                if let Some(packet) = radio.receive(&mut buf).await {
                    match Packet::from_bytes(&packet) {
                        Some(mut telemetry) => {
                            serial_write(&mut serial, telemetry.as_bytes());
                        }
                        None => {
                            serial_write(&mut serial, b"Failed to write");
                        }
                    };
                }
            }
            None => {
                serial_write(&mut serial, b"Radio -> Failed to initialize");

                drop(radio);
                radio = Radio::init(arguments.reborrow()).await;
            }
        }

        Timer::after_millis(DELAY).await;
    }
}

fn serial_write(serial: &mut Uart<'_, esp_hal::Blocking>, words: &[u8]) {
    let _ = serial.write(words);
    let _ = serial.flush();
}
