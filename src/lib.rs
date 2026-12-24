#![warn(missing_docs)]
#![cfg_attr(not(test), no_std)]

//! This is an asynchronous, `no_std::no-alloc` Rust driver for the
//! [MAX30105](https://www.analog.com/media/en/technical-documentation/data-sheets/MAX30105.pdf) optical particle sensor,
//! built on [embedded-hal-async](https://crates.io/crates/embedded-hal-async) and therefore the driver is platform independent.
//!
//! `MAX30105` connects an [embedded-hal-async](https://crates.io/crates/embedded-hal-async)
//! `I2C` bus and `Delay` provider to the sensor. Use [`Configuration`] to choose acquisition
//! settings and enabled interrupts, then pass it to [`MAX30105::configure`].
//!
//! # Basic configuration
//!
//! The concrete I2C and delay types come from the application. The following
//! example is generic over implementations of the [embedded-hal-async](https://crates.io/crates/embedded-hal-async)
//! traits:
//!
//! [`Configuration::default`] enables single-LED particle sensing (LED 1/red)
//! without FIFO averaging or rollover. It uses the 2048 ADC range, 50 samples
//! per second, a 69 microsecond pulse width, and pulse amplitude `0x24`.
//!
//! ```no_run
//! use embedded_hal_async::{delay::DelayNs, i2c::I2c};
//! use max30105::{Configuration, MAX30105};
//!
//! async fn configure_sensor<I2C, Delay>(i2c: I2C, delay: Delay)
//! where
//!     I2C: I2c,
//!     Delay: DelayNs,
//! {
//!     let mut sensor = MAX30105::new(i2c, delay);
//!     let config = Configuration::default();
//!     let _ = sensor.configure(&config).await;
//! }
//! ```
//!
//! # Custom settings
//!
//! ```no_run
//! use embedded_hal_async::{delay::DelayNs, i2c::I2c};
//! use max30105::{
//!     register::{
//!         fifo::SampleAveraging,
//!         interrupt::Interrupt,
//!         mode::{AdcRange, Mode, PulseWidth, SampleRate},
//!     },
//!     Configuration, MAX30105,
//! };
//!
//! async fn configure_with_interrupt<I2C, Delay>(i2c: I2C, delay: Delay)
//! where
//!     I2C: I2c,
//!     Delay: DelayNs,
//! {
//!     let mut sensor = MAX30105::new(i2c, delay);
//!     let config = Configuration {
//!         interrupts: [Interrupt::DataReady],
//!         sample_averaging: SampleAveraging::Four,
//!         rollover_enabled: true,
//!         mode: Mode::ParticleSensingOne,
//!         adc_range: AdcRange::Range4096,
//!         sample_rate: SampleRate::SamplesPerSecond100,
//!         pulse_width: PulseWidth::Microseconds118,
//!         pulse_amplitude: 0x24,
//!     };
//!     let _ = sensor.configure(&config).await;
//! }
//! ```
//!
//! # Reading FIFO data
//!
//! After configuration, read FIFO samples in channel-major order. The default
//! configuration uses one particle-sensing channel, so each 32-bit entry is
//! one sample.
//!
//! ```no_run
//! use embedded_hal_async::{delay::DelayNs, i2c::I2c};
//! use max30105::{Configuration, MAX30105};
//!
//! async fn read_fifo<I2C, Delay>(i2c: I2C, delay: Delay)
//! where
//!     I2C: I2c,
//!     Delay: DelayNs,
//! {
//!     let mut sensor = MAX30105::new(i2c, delay);
//!     let config = Configuration::default();
//!     if sensor.configure(&config).await.is_err() {
//!         return;
//!     }
//!     let mut samples = [0u32; 32];
//!     let count = match sensor.read_fifo_data(&mut samples).await {
//!         Ok(count) => count as usize,
//!         Err(_) => return,
//!     };
//!     for sample in &samples[..count] {
//!         let _ = *sample;
//!     }
//! }
//! ```
//!
//! # Interrupt-driven FIFO reading
//!
//! Enable the FIFO data-ready interrupt and wait for the sensor interrupt pin
//! to become active before reading and acknowledging the interrupt status.
//! Sensor interrupt flags are cleared by reading the status registers.
//!
//! ```no_run
//! use embedded_hal_async::{
//!     delay::DelayNs,
//!     digital::Wait,
//!     i2c::I2c,
//! };
//! use max30105::{
//!     register::{
//!         fifo::SampleAveraging,
//!         interrupt::Interrupt,
//!         mode::{AdcRange, Mode, PulseWidth, SampleRate},
//!     },
//!     Configuration, MAX30105,
//! };
//!
//! async fn read_on_interrupt<I2C, Delay, InterruptPin>(
//!     i2c: I2C,
//!     delay: Delay,
//!     mut interrupt_pin: InterruptPin,
//! ) where
//!     I2C: I2c,
//!     Delay: DelayNs,
//!     InterruptPin: Wait,
//! {
//!     let mut sensor = MAX30105::new(i2c, delay);
//!     let config = Configuration {
//!         interrupts: [Interrupt::DataReady],
//!         sample_averaging: SampleAveraging::None,
//!         rollover_enabled: true,
//!         mode: Mode::ParticleSensingOne,
//!         adc_range: AdcRange::Range2048,
//!         sample_rate: SampleRate::SamplesPerSecond50,
//!         pulse_width: PulseWidth::Microseconds69,
//!         pulse_amplitude: 0x24,
//!     };
//!     if sensor.configure(&config).await.is_err() {
//!         return;
//!     }
//!     loop {
//!         if interrupt_pin.wait_for_low().await.is_err() {
//!             return;
//!         }
//!         let status = match sensor.get_interrupt_status().await {
//!             Ok(status) => status,
//!             Err(_) => continue,
//!         };
//!         if status.is_data_ready() {
//!             let mut samples = [0u32; 32];
//!             let _ = sensor.read_fifo_data(&mut samples).await;
//!         }
//!     }
//! }
//! ```

pub mod register;

mod configuration;
mod max30105;

pub use configuration::Configuration;
pub use max30105::MAX30105;
