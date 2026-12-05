#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
// #![warn(clippy::large_stack_frames)]

use embassy_executor::Spawner;
use embassy_time::Timer;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;
use esp_hal::uart::{Config, Uart};
use firmware::radio::Radio;
use heapless::format;
use shared_no_std::radio::RadioInitArguments;
use shared_std::{DELAY, radio::Packet};
extern crate alloc;

esp_bootloader_esp_idf::esp_app_desc!();

mod firmware;

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    let sw_interrupt =
        esp_hal::interrupt::software::SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    esp_rtos::start(timg0.timer0, sw_interrupt.software_interrupt0);

    // -- Serial --
    let mut serial = Uart::new(peripherals.UART0, Config::default().with_baudrate(115_200))
        .unwrap()
        .into_async();

    // -- Radio --
    let mut arguments = RadioInitArguments {
        sclk: peripherals.GPIO32.into(),
        mosi: peripherals.GPIO25.into(),
        miso: peripherals.GPIO27.into(),
        cs: peripherals.GPIO14.into(),
        spi: peripherals.SPI2.into(),
        gdo0: peripherals.GPIO35.into(),
        gdo2: peripherals.GPIO33.into(),
        dma_channel: peripherals.DMA_SPI2.into(),
    };
    let mut radio = Radio::init(arguments.reborrow()).await;

    let mut buf = [0_u8; 128];

    loop {
        if let Some(ref mut radio) = radio {
            if let Some(packet) = radio.receive(&mut buf).await {
                let data_struct = Packet::from_bytes(&packet).unwrap();
                let data_str = format!(
                    128;
                    "{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    data_struct.inertial_data.acceleration_x_ms2,
                    data_struct.inertial_data.acceleration_y_ms2,
                    data_struct.inertial_data.acceleration_z_ms2,
                    data_struct.inertial_data.angular_velocity_x_deg_per_s,
                    data_struct.inertial_data.angular_velocity_y_deg_per_s,
                    data_struct.inertial_data.angular_velocity_z_deg_per_s,
                    data_struct.inertial_data.g_force_x,
                    data_struct.inertial_data.g_force_y,
                    data_struct.inertial_data.g_force_z,
                    data_struct.barometric_data.altitude_m,
                    data_struct.barometric_data.pressure_hpa,
                    data_struct.barometric_data.qfe_hpa,
                    data_struct.barometric_data.temperature_c
                )
                .unwrap();
                serial.write_async(data_str.as_bytes()).await.unwrap();
            }
        } else {
            serial
                .write_async(b"Radio -> Failed to initialize")
                .await
                .unwrap();

            drop(radio);
            radio = Radio::init(arguments.reborrow()).await;
        }

        Timer::after_millis(DELAY).await;
    }
}
