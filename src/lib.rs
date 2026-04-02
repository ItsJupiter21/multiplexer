#![no_std]
#![no_main]

/// Multiplexer driver for the RP2040/2450, using 4 select pins and an enable pin to control up to 16 channels. The signal pin is connected to the ADC input, allowing for reading analog values from the selected channel.
/// designed for the TI CD74HC4067 chip, but should work with any others
/// Link: https://www.ti.com/product/CD74HC4067
///
/// Breakout boards: Sparkfun BOB-09056 or HW-178
pub mod multiplexer {
    use embassy_rp::adc::{Adc, AdcPin, Channel};
    use embassy_rp::{
        self as hal,
        gpio::{self, Level, Output, Pull},
    };

    use embassy_rp::adc::{self};

    // For ADC
    //Panic Handler
    use panic_probe as _;
    // Defmt Logging
    use defmt::trace;
    use defmt_rtt as _;

    pub struct Multiplex<'a> {
        /// Multiplexer select pins, s0-s3
        /// s0 is the least significant bit
        s0: Output<'a>,
        s1: Output<'a>,
        s2: Output<'a>,
        s3: Output<'a>,
        en: Output<'a>,
        sig: Option<Channel<'a>>,
        channel: u8,
    }

    /// Creates a new Multiplex instance with the given select pins, enable pin, and signal pin.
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

        /// Creates a new Multiplex instance with the given select pins and enable pin, but without a signal pin.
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

        /// enables the multiplexer by setting the enable pin low
        pub fn enable(&mut self) {
            self.en.set_low();
            trace!("Enable multiplexer")
        }

        /// disables the multiplexer by setting the enable pin high
        pub fn disable(&mut self) {
            self.en.set_high();
            trace!("Disable multiplexer")
        }

        /// only ch0-15 exist,
        /// will err if channel > 15
        /// Disables the mutliplexer on the procsess.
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
        /// reads the active channel, doesnt enable beforehand.
        pub async fn adc_read(
            &mut self,
            adc: &mut Adc<'static, adc::Async>,
        ) -> Result<u16, &'static str> {
            let pin = self.sig.as_mut().ok_or("No channel defined.")?;

            let adc_reading = adc.read(pin).await;

            trace!("ADC value: {}", adc_reading);
            match adc_reading {
                Ok(val) => Ok(val),
                Err(_) => Err("Something went wrong"),
            }
        }

        /// does eveything, sets the channel, enables the multiplexer, reads the adc value, and disables the multiplexer.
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
}
