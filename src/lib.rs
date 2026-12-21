#![warn(missing_docs)]
#![cfg_attr(not(test), no_std)]

//! Async, `no_std` driver for the MAX30105 optical particle sensor.
//!
//! `MAX30105` connects an `embedded-hal-async` I2C bus and delay provider to
//! the sensor. Use [`Configuration`] to choose acquisition settings and
//! enabled interrupts, then pass it to [`MAX30105::configure`].
//!
//! # Basic configuration
//!
//! The concrete I2C and delay types come from the application. The following
//! example is generic over implementations of the `embedded-hal-async` traits:
//!
//! ```no_run
//! use embedded_hal_async::{delay::DelayNs, i2c::I2c};
//! use max30105::{configuration::Configuration, MAX30105};
//!
//! async fn configure_sensor<I2C, Delay>(i2c: I2C, delay: Delay)
//! where
//!     I2C: I2c,
//!     Delay: DelayNs,
//! {
//!     let mut sensor = MAX30105::new(i2c, delay);
//!     let config = Configuration::<0>::default();
//!     let _ = sensor.configure(&config).await;
//! }
//! ```
//!
//! # Custom settings
//!
//! ```no_run
//! use embedded_hal_async::{delay::DelayNs, i2c::I2c};
//! use max30105::{
//!     configuration::Configuration,
//!     register::{
//!         fifo::SampleAveraging,
//!         interrupt::Interrupt,
//!         mode::{AdcRange, Mode, PulseWidth, SampleRate},
//!     },
//!     MAX30105,
//! };
//!
//! async fn configure_with_interrupt<I2C, Delay>(i2c: I2C, delay: Delay)
//! where
//!     I2C: I2c,
//!     Delay: DelayNs,
//! {
//!     let mut sensor = MAX30105::new(i2c, delay);
//!     let config = Configuration::<1> {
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

pub mod configuration;
pub mod max30105;
pub mod oximetry;
pub mod register;

pub use max30105::MAX30105;
pub use oximetry::Oxymetry;
