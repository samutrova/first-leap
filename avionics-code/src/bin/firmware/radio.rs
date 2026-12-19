use cc1101_embassy::Cc1101;
use embedded_hal_bus::spi::ExclusiveDevice;
use esp_hal::{
    dma::{DmaRxBuf, DmaTxBuf},
    dma_buffers,
    gpio::{Input, InputConfig, Level, Output, OutputConfig},
    spi::master::{Config, Spi},
    time::Rate,
};
use shared_no_std::radio::{MyRadioConfig, RadioInitArguments};

use crate::RADIO_READY;

pub struct Radio<'a>(
    Cc1101<
        ExclusiveDevice<
            esp_hal::spi::master::SpiDmaBus<'a, esp_hal::Async>,
            Output<'a>,
            embedded_hal_bus::spi::NoDelay,
        >,
        Input<'a>,
        Input<'a>,
    >,
);

impl<'a> Radio<'a> {
    pub async fn init(arguments: RadioInitArguments<'a>) -> Option<Self> {
        let (rx_buffer, rx_descriptor, tx_buffer, tx_descriptor) = dma_buffers!(64);
        let dma_rx_buf = DmaRxBuf::new(rx_descriptor, rx_buffer).unwrap();
        let dma_tx_buf = DmaTxBuf::new(tx_descriptor, tx_buffer).unwrap();

        let spi_bus = Spi::new(
            arguments.spi,
            Config::default()
                .with_frequency(Rate::from_khz(100))
                .with_mode(esp_hal::spi::Mode::_0),
        )
        .unwrap()
        .with_sck(arguments.sclk)
        .with_mosi(arguments.mosi)
        .with_miso(arguments.miso)
        .with_dma(arguments.dma_channel)
        .with_buffers(dma_rx_buf, dma_tx_buf)
        .into_async();

        let cs = Output::new(arguments.cs, Level::High, OutputConfig::default());
        let spi_device = ExclusiveDevice::new_no_delay(spi_bus, cs).unwrap();

        let gdo0 = Input::new(arguments.gdo0, InputConfig::default());
        let gdo2 = Input::new(arguments.gdo2, InputConfig::default());

        let radio = Cc1101::new(spi_device, gdo0, gdo2).await;

        match radio {
            Ok(mut radio) => match radio.configure(&MyRadioConfig::get_config()).await {
                Ok(_) => {
                    unsafe {
                        log::info!("Radio configuration...OK");
                        RADIO_READY = true;
                    }
                    Some(Radio(radio))
                }
                Err(e) => {
                    unsafe {
                        log::info!("Radio configuration...ERROR");
                        RADIO_READY = false;
                    }

                    log::error!("Radio -> Failed to configure: {:#?}", e);
                    None
                }
            },
            Err(e) => {
                unsafe {
                    log::info!("Radio creation...ERROR");
                    RADIO_READY = false;
                }

                log::error!("Radio -> {:#?}", e);
                None
            }
        }
    }

    pub async fn transmit(&mut self, data: &[u8]) {
        match self.0.transmit(data).await {
            Ok(_) => unsafe {
                log::info!("Radio transmission...OK");
                RADIO_READY = true;
            },
            Err(e) => {
                unsafe {
                    log::info!("Radio transmission...ERROR");
                    RADIO_READY = false;
                }
                log::error!("Radio -> Failed to transmit data: {:#?}", e)
            }
        }
    }
}
