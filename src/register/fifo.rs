//! FIFO registers.
//!
//! These registers control FIFO pointer state, stored data, and FIFO
//! configuration such as sample averaging and address rollover.

use embedded_hal_async::i2c::{self};

use crate::configuration::Configuration;
use crate::register::{
  HIGH_VALUE, LOW_VALUE, ReadWriteRegister, ReadableRegister, Register, WritableRegister,
};

/// FIFO write-pointer register pointing to the location where the next sample will be written.
pub(crate) struct FIFOWritePointerRegister;

/// FIFO overflow-counter register that counts the number of times the FIFO has overflowed.
pub(crate) struct FIFOOverflowCounterRegister;

/// FIFO read-pointer register pointing to the location of the next sample to be read.
pub(crate) struct FIFOReadPointerRegister;

/// FIFO data register that provides access to the 32-slot circular FIFO buffer.
///
/// Reading this register returns the next stored sample, and repeated reads can
/// be used to burst-read FIFO contents according to the FIFO read pointer. FIFO
/// entries are read as three bytes: the 18-bit ADC value is contained in bits
/// 17:0, with the most-significant byte providing ADC bits 17:10, the middle
/// byte providing bits 9:2, and ADC bits 1:0 in bits 7:6 of the least-significant
/// byte. The remaining two bits of the least-significant byte are zero. In
/// multi-LED or multi-channel configurations, the channel data are read as
/// consecutive three-byte FIFO entries.
pub(crate) struct FIFODataRegister;

/// FIFO configuration register.
pub(crate) struct FIFOConfigurationRegister;

impl Register for FIFOWritePointerRegister {
  const ADDRESS: u8 = 0x04;
}

impl ReadWriteRegister for FIFOWritePointerRegister {
  async fn configure<I2C: i2c::I2c, const N: usize>(
    _i2c: &mut I2C,
    _config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    Self::write(_i2c, 0).await
  }
}

impl Register for FIFOOverflowCounterRegister {
  const ADDRESS: u8 = 0x05;
}

impl ReadWriteRegister for FIFOOverflowCounterRegister {
  async fn configure<I2C: i2c::I2c, const N: usize>(
    _i2c: &mut I2C,
    _config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    Self::write(_i2c, 0).await
  }
}

impl Register for FIFOReadPointerRegister {
  const ADDRESS: u8 = 0x06;
}

impl ReadWriteRegister for FIFOReadPointerRegister {
  async fn configure<I2C: i2c::I2c, const N: usize>(
    _i2c: &mut I2C,
    _config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    Self::write(_i2c, 0).await
  }
}

impl Register for FIFODataRegister {
  const ADDRESS: u8 = 0x07;
}

impl ReadWriteRegister for FIFODataRegister {}

impl FIFODataRegister {
  const FIFO_SIZE: u8 = 32;

  /// Reads available FIFO entries into a channel-interleaved data buffer.
  ///
  /// The returned value is the number of samples (channel groups) read.
  pub(crate) async fn read_fifo<I2C: i2c::I2c>(
    i2c: &mut I2C,
    data: &mut [u32],
    channels: usize,
  ) -> Result<u8, I2C::Error> {
    if channels == 0 {
      return Ok(0);
    }

    let write_pointer = FIFOWritePointerRegister::read(i2c).await?;
    let read_pointer = FIFOReadPointerRegister::read(i2c).await?;
    let available_entries = (write_pointer.wrapping_sub(read_pointer)) & 0x1F;
    let complete_entries = available_entries - (available_entries % channels as u8);
    let fifo_capacity_samples = Self::FIFO_SIZE / channels as u8;
    let buffer_capacity_samples = data.len() / channels;
    let samples = core::cmp::min(
      core::cmp::min(complete_entries / channels as u8, fifo_capacity_samples),
      buffer_capacity_samples as u8,
    );

    if samples == 0 {
      return Ok(0);
    }

    let byte_count = usize::from(samples) * channels * 3;
    let mut batch = [0u8; 32 * 3];
    i2c
      .write_read(
        crate::register::DEVICE_ADDRESS,
        &[Self::ADDRESS],
        &mut batch[..byte_count],
      )
      .await?;

    for sample in 0..usize::from(samples) {
      for channel in 0..channels {
        let offset = (sample * channels + channel) * 3;

        data[sample * channels + channel] = (u32::from(batch[offset]) << 16)
          | (u32::from(batch[offset + 1]) << 8)
          | u32::from(batch[offset + 2]);
      }
    }

    Ok(samples)
  }
}

impl FIFOConfigurationRegister {
  const SAMPLE_AVERAGING_POS: u8 = 5;
  const ROLLOVER_ENABLE_POS: u8 = 4;
  const FIFO_ALMOST_FULL_MASK: u8 = 0x0F;

  /// Sets the number of remaining FIFO samples that triggers an almost-full interrupt.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the FIFO configuration register read or write fails.
  pub(crate) async fn set_almost_full_samples<I2C: i2c::I2c>(
    i2c: &mut I2C,
    samples: FifoAlmostFullSamples,
  ) -> Result<(), I2C::Error> {
    let mut config = Self::read(i2c).await?;
    config =
      (config & !Self::FIFO_ALMOST_FULL_MASK) | (samples as u8 & Self::FIFO_ALMOST_FULL_MASK);
    Self::write(i2c, config).await
  }
}

impl Register for FIFOConfigurationRegister {
  const ADDRESS: u8 = 0x08;
}

impl ReadWriteRegister for FIFOConfigurationRegister {
  async fn configure<I2C: i2c::I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    let fifo_config = (config.sample_averaging as u8) << Self::SAMPLE_AVERAGING_POS
      | (if config.rollover_enabled {
        HIGH_VALUE
      } else {
        LOW_VALUE
      }) << Self::ROLLOVER_ENABLE_POS;
    Self::write(i2c, fifo_config).await
  }
}

/// Number of samples averaged for each FIFO sample.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleAveraging {
  /// Do not average samples.
  None = 0x00,

  /// Average two samples.
  Two = 0x01,

  /// Average four samples.
  Four = 0x02,

  /// Average eight samples.
  Eight = 0x03,

  /// Average sixteen samples.
  Sixteen = 0x04,

  /// Average thirty-two samples.
  ThirtyTwo = 0x05,
}

/// FIFO almost-full threshold, expressed as available empty slots.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FifoAlmostFullSamples {
  /// Trigger with 32 remaining empty samples.
  ThirtyTwo = 0x00,

  /// Trigger with 31 remaining empty samples.
  ThirtyOne = 0x01,

  /// Trigger with 30 remaining empty samples.
  Thirty = 0x02,

  /// Trigger with 29 remaining empty samples.
  TwentyNine = 0x03,

  /// Trigger with 28 remaining empty samples.
  TwentyEight = 0x04,

  /// Trigger with 27 remaining empty samples.
  TwentySeven = 0x05,

  /// Trigger with 26 remaining empty samples.
  TwentySix = 0x06,

  /// Trigger with 25 remaining empty samples.
  TwentyFive = 0x07,

  /// Trigger with 24 remaining empty samples.
  TwentyFour = 0x08,

  /// Trigger with 23 remaining empty samples.
  TwentyThree = 0x09,

  /// Trigger with 22 remaining empty samples.
  TwentyTwo = 0x0A,

  /// Trigger with 21 remaining empty samples.
  TwentyOne = 0x0B,

  /// Trigger with 20 remaining empty samples.
  Twenty = 0x0C,

  /// Trigger with 19 remaining empty samples.
  Nineteen = 0x0D,

  /// Trigger with 18 remaining empty samples.
  Eighteen = 0x0E,

  /// Trigger with 17 remaining empty samples.
  Seventeen = 0x0F,
}
