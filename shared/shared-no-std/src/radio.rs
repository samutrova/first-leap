use cc1101_embassy::{Modulation, RadioConfig, TxPower};
use esp_hal::{dma::AnySpiDmaChannel, gpio::AnyPin, spi::master::AnySpi};

pub struct MyRadioConfig;
impl MyRadioConfig {
    const FREQUENCY_HZ: u32 = 433_920_000;
    const BAUD_RATE: u32 = 76_800;
    const MODULATION: Modulation = Modulation::Gfsk;
    const TX_POWER: TxPower = TxPower::Dbm10;
    const CHANNEL: u8 = 0;
    const APPEND_STATUS: bool = true;
    const CRC_ENABLE: bool = false;

    pub fn get_config() -> RadioConfig {
        RadioConfig::new()
            .frequency_hz(Self::FREQUENCY_HZ)
            .baud_rate(Self::BAUD_RATE)
            .modulation(Self::MODULATION)
            .tx_power(Self::TX_POWER)
            .channel(Self::CHANNEL)
            .append_status(Self::APPEND_STATUS)
            .crc_enable(Self::CRC_ENABLE)
    }
}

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
