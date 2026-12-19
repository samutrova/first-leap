use Hasard_bmp280::{Bmp280, Bmp280Address, Bmp280Config};
use embassy_time::Timer;
use esp_hal::{
    gpio::AnyPin,
    i2c::master::{AnyI2c, Config, I2c},
    time::Rate,
};

use crate::BAROMETER_READY;

pub struct Barometer<'a>(Bmp280<I2c<'a, esp_hal::Async>>);

pub struct BarometerData {
    pub pressure_hpa: f32,
    pub temperature_c: f32,
}

impl<'a> Barometer<'a> {
    pub async fn init(sda: AnyPin<'a>, scl: AnyPin<'a>, i2c_bus: AnyI2c<'a>) -> Option<Self> {
        let i2c = I2c::new(
            i2c_bus,
            Config::default().with_frequency(Rate::from_khz(100)),
        )
        .unwrap()
        .with_sda(sda)
        .with_scl(scl)
        .into_async();

        let barometer = Bmp280::new(i2c, Bmp280Address::Secondary, Bmp280Config::default()).await;

        // Stabilise sensor values
        Timer::after_millis(1000).await;

        match barometer {
            Ok(barometer) => {
                unsafe {
                    log::info!("Barometer initialization...OK");
                    BAROMETER_READY = true;
                }
                Some(Barometer(barometer))
            }
            Err(e) => {
                unsafe {
                    log::error!("Barometer initialization...ERROR");
                    BAROMETER_READY = false;
                }

                log::error!("Barometer -> {:#?}", e);
                None
            }
        }
    }

    pub async fn read(&mut self) -> Option<BarometerData> {
        match self.0.read().await {
            Ok(data) => {
                unsafe {
                    log::info!("Barometer reading...OK");
                    BAROMETER_READY = true;
                }
                Some(BarometerData {
                    pressure_hpa: data.pressure_hpa(),
                    temperature_c: data.temperature_celsius(),
                })
            }
            Err(e) => {
                unsafe {
                    log::info!("Barometer reading...ERROR");
                    BAROMETER_READY = false;
                }

                log::error!("Barometer -> Failed to read data: {:#?}", e);
                None
            }
        }
    }
}
