#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp as hal;
use embassy_rp::block::ImageDef;
use embassy_time::Timer;

// For ADC
use embassy_rp::adc::InterruptHandler;
use embassy_rp::adc::{Adc, Config as AdcConfig};
use embassy_rp::bind_interrupts;

//Panic Handler
use panic_probe as _;

// Defmt Logging
use defmt::info;
use defmt_rtt as _;

use embassy_multiplexer::multiplexer::{self, Multiplex};

/// Tell the Boot ROM about our application
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: ImageDef = hal::block::ImageDef::secure_exe();

bind_interrupts!(struct Irqs {
    ADC_IRQ_FIFO => InterruptHandler;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    let mut adc = Adc::new(p.ADC, Irqs, AdcConfig::default());

    let mut plex = Multiplex::new(p.PIN_19, p.PIN_18, p.PIN_17, p.PIN_16, p.PIN_20, p.PIN_28);

    loop {
        for i in 0..16 {
            let result = plex.read_channel(i, &mut adc).await.unwrap();
            info!("channel= {}, result = {}", i, result);
            Timer::after_millis(50).await;
        }
        Timer::after_millis(100).await;
    }
}

// End of file
