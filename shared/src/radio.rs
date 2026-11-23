use cc1101_embassy::{Modulation, TxPower};
use esp_hal::{dma::AnySpiDmaChannel, gpio::AnyPin, spi::master::AnySpi};

use crate::telemetry::{
    barometric_data::BarometricData, inertial_data::InertialData, telemetry_data::Telemetry,
};

pub const FREQUENCY_HZ: u32 = 433_920_000;
pub const BAUD_RATE: u32 = 38_400;
pub const MODULATION: Modulation = Modulation::Gfsk;
pub const TX_POWER: TxPower = TxPower::Dbm10;
pub const CHANNEL: u8 = 0;
pub const APPEND_STATUS: bool = true;

pub struct RadioInitArguments<'a> {
    pub sclk: AnyPin<'a>,
    pub mosi: AnyPin<'a>,
    pub miso: AnyPin<'a>,
    pub cs: AnyPin<'a>,
    pub spi: AnySpi<'a>,
    pub gdo0: AnyPin<'a>,
    pub gdo2: AnyPin<'a>,
    pub dma_channel: AnySpiDmaChannel<'a>,
}

impl<'a> RadioInitArguments<'a> {
    pub fn reborrow(&mut self) -> RadioInitArguments<'_> {
        RadioInitArguments {
            sclk: self.sclk.reborrow(),
            mosi: self.mosi.reborrow(),
            miso: self.miso.reborrow(),
            cs: self.cs.reborrow(),
            spi: self.spi.reborrow(),
            gdo0: self.gdo0.reborrow(),
            gdo2: self.gdo2.reborrow(),
            dma_channel: self.dma_channel.reborrow(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Packet<'a> {
    pub data: &'a [u8],
    pub rssi_dbm: i16,
    pub lqi: u8,
}
unsafe impl bytemuck::Zeroable for Packet<'_> {}
unsafe impl bytemuck::AnyBitPattern for Packet<'static> {}

impl<'a> Packet<'a> {
    pub fn from_bytes(&self) -> Telemetry {
        if let Some(inertial_data) = InertialData::from_bytes(self.data) {
            return Telemetry {
                inertial_data: Some(inertial_data),
                barometric_data: None,
            };
        }

        if let Some(barometric_data) = BarometricData::from_bytes(self.data) {
            return Telemetry {
                inertial_data: None,
                barometric_data: Some(barometric_data),
            };
        }

        Telemetry::default()
    }
}
