#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::block::ImageDef;
use embassy_rp::{
    self as hal,
    gpio::{self, Level, Output, Pull},
};
use embassy_time::Timer;

use embassy_rp::adc::{self, InterruptHandler};
use embassy_rp::bind_interrupts;

// For ADC
use embassy_rp::adc::{Adc, AdcPin, Channel, Config as AdcConfig};

//Panic Handler
use panic_probe as _;
// Defmt Logging
use defmt::{info, trace};
use defmt_rtt as _;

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
        }
        Timer::after_millis(100).await;
    }
}

//#[derive(Debug)]
pub struct Multiplex<'a> {
    s0: Output<'a>,
    s1: Output<'a>,
    s2: Output<'a>,
    s3: Output<'a>,
    en: Output<'a>,
    sig: Option<Channel<'a>>,
    channel: u8,
}

impl<'a> Multiplex<'a> {
    pub fn new(
        s0_pin: hal::Peri<'a, impl gpio::Pin>,
        s1_pin: hal::Peri<'a, impl gpio::Pin>,
        s2_pin: hal::Peri<'a, impl gpio::Pin>,
        s3_pin: hal::Peri<'a, impl gpio::Pin>,
        en_pin: hal::Peri<'a, impl gpio::Pin>,
        sig_pin: hal::Peri<'a, impl AdcPin>,
    ) -> Self {
        Multiplex {
            s3: Output::new(s3_pin, Level::Low),
            s2: Output::new(s2_pin, Level::Low),
            s1: Output::new(s1_pin, Level::Low),
            s0: Output::new(s0_pin, Level::Low),
            en: Output::new(en_pin, Level::High),
            sig: Some(Channel::new_pin(sig_pin, Pull::None)),
            channel: 0,
        }
    }
    pub fn new_without_adc(
        s0_pin: hal::Peri<'a, impl gpio::Pin>,
        s1_pin: hal::Peri<'a, impl gpio::Pin>,
        s2_pin: hal::Peri<'a, impl gpio::Pin>,
        s3_pin: hal::Peri<'a, impl gpio::Pin>,
        en_pin: hal::Peri<'a, impl gpio::Pin>,
    ) -> Self {
        Multiplex {
            s3: Output::new(s3_pin, Level::Low),
            s2: Output::new(s2_pin, Level::Low),
            s1: Output::new(s1_pin, Level::Low),
            s0: Output::new(s0_pin, Level::Low),
            en: Output::new(en_pin, Level::High),
            sig: None,
            channel: 0,
        }
    }

    // fn get_state(&mut self) -> (bool, u8) {
    //   (self.en.get_output_level().into(), self.channel)
    //    }
    ///sets the to enable(on true) or disable(on false)
    //  fn set_enable_state(&mut self, state: bool) {
    //    match state {
    //      true => self.enable(),
    //    false => self.disable(),
    //}
    //}
    pub fn enable(&mut self) {
        self.en.set_low();
        trace!("Enable multiplexer")
    }

    pub fn disable(&mut self) {
        self.en.set_high();
        trace!("Disable multiplexer")
    }

    /// only ch0-15 exist
    pub fn set_channel(&mut self, channel: u8) -> Result<(), &'static str> {
        if channel > 15 {
            return Err("Channel undefined");
        }

        self.disable();

        let mut values = (0..4).map(|n: u8| (channel >> n) & 1 == 1);
        self.s0.set_level(Level::from(values.next().unwrap()));
        self.s1.set_level(Level::from(values.next().unwrap()));
        self.s2.set_level(Level::from(values.next().unwrap()));
        self.s3.set_level(Level::from(values.next().unwrap()));

        self.channel = channel;
        trace!("Set multiplexer channel to {}", channel);
        Ok(())
    }

    pub async fn adc_read(
        &mut self,
        adc: &mut Adc<'static, adc::Async>,
    ) -> Result<u16, &'static str> {
        let pin = self.sig.as_mut().ok_or("owo")?;

        let adc_reading = adc.read(pin).await;

        trace!("ADC value: {}", adc_reading);
        match adc_reading {
            Ok(val) => Ok(val),
            Err(_) => Err("Something went wrong"),
        }
    }
    pub async fn read_channel(
        &mut self,
        channel: u8,
        adc: &mut Adc<'static, adc::Async>,
    ) -> Result<u16, &'static str> {
        self.set_channel(channel)?;
        self.enable();

        let res = self.adc_read(adc).await;
        self.disable();
        res
    }
}

// End of file
