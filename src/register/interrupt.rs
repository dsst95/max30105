//! Interrupt status and enable registers.
//!
//! Interrupt sources are split across two status registers and two enable
//! registers.

use embedded_hal_async::i2c::I2c;

use crate::configuration::Configuration;
use crate::register::{ReadWriteRegister, ReadableRegister, Register, WritableRegister};

/// Interrupt status register 1.
pub(crate) struct InterruptStatusRegister;

/// Interrupt status register 2.
pub(crate) struct InterruptStatus2Register;

/// Interrupt enable register 1.
pub(crate) struct InterruptEnableRegister;

/// Interrupt enable register 2.
pub(crate) struct InterruptEnable2Register;

impl InterruptStatusRegister {
  const PROXIMITY_POS: u8 = 4;
  const PROXIMITY_MASK: u8 = 0x01 << Self::PROXIMITY_POS;
  const AMBIENT_LIGHT_CANCELLATION_POS: u8 = 5;
  const AMBIENT_LIGHT_CANCELLATION_MASK: u8 = 0x01 << Self::AMBIENT_LIGHT_CANCELLATION_POS;
  const DATA_READY_POS: u8 = 6;
  const DATA_READY_MASK: u8 = 0x01 << Self::DATA_READY_POS;
  const ALMOST_FULL_POS: u8 = 7;
  const ALMOST_FULL_MASK: u8 = 0x01 << Self::ALMOST_FULL_POS;
  const POWER_READY_MASK: u8 = 0x01;

  /// Reads interrupt status register 1 and updates the corresponding status flags.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the status register read fails.
  pub(crate) async fn get_interrupts<I2C: I2c>(
    i2c: &mut I2C,
    status: &mut InterruptStatus,
  ) -> Result<(), I2C::Error> {
    status.interrupts = Self::read(i2c).await?;

    Ok(())
  }
}

impl Register for InterruptStatusRegister {
  const ADDRESS: u8 = 0x00;
}

impl ReadableRegister for InterruptStatusRegister {}

impl InterruptStatus2Register {
  const TEMPERATURE_READY_POS: u8 = 1;
  const TEMPERATURE_READY_MASK: u8 = 0x01 << Self::TEMPERATURE_READY_POS;

  /// Reads interrupt status register 2 and updates the temperature-ready flag.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the status register read fails.
  pub(crate) async fn get_interrupts<I2C: I2c>(
    i2c: &mut I2C,
    status: &mut InterruptStatus,
  ) -> Result<(), I2C::Error> {
    status.interrupts2 = Self::read(i2c).await?;

    Ok(())
  }
}

impl Register for InterruptStatus2Register {
  const ADDRESS: u8 = 0x01;
}

impl ReadableRegister for InterruptStatus2Register {}

impl InterruptEnableRegister {
  const PROXIMITY_POS: u8 = 4;
  const AMBIENT_LIGHT_CANCELLATION_POS: u8 = 5;
  const DATA_READY_POS: u8 = 6;
  const ALMOST_FULL_POS: u8 = 7;
}

impl Register for InterruptEnableRegister {
  const ADDRESS: u8 = 0x02;
}

impl ReadWriteRegister for InterruptEnableRegister {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    let enabled = config
      .interrupts
      .iter()
      .fold(0, |mask, interrupt| mask | *interrupt as u16);
    Self::write(i2c, enabled as u8).await
  }
}

impl InterruptEnable2Register {
  const INTERRUPT_VALUES_POS: u8 = 8;
  const TEMPERATURE_READY_POS: u8 = 1;
}

impl Register for InterruptEnable2Register {
  const ADDRESS: u8 = 0x03;
}

impl ReadWriteRegister for InterruptEnable2Register {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    let enabled = config
      .interrupts
      .iter()
      .fold(0, |mask, interrupt| mask | *interrupt as u16);
    Self::write(i2c, (enabled >> Self::INTERRUPT_VALUES_POS) as u8).await
  }
}

/// A snapshot of the interrupt conditions reported by the sensor.
///
/// Reading the status registers may clear their interrupt flags on the sensor.
/// Call [`MAX30105::get_interrupt_status`](crate::max30105::MAX30105::get_interrupt_status)
/// to read an updated snapshot.
pub struct InterruptStatus {
  pub(super) interrupts: u8,
  pub(super) interrupts2: u8,
}

impl InterruptStatus {
  /// Creates a new [`InterruptStatus`] with all flags cleared.
  pub(crate) fn new() -> Self {
    Self {
      interrupts: 0,
      interrupts2: 0,
    }
  }

  /// Returns whether the power-ready interrupt flag is set.
  pub fn is_power_ready(&self) -> bool {
    (self.interrupts & InterruptStatusRegister::POWER_READY_MASK) != 0
  }

  /// Returns whether the proximity interrupt flag is set.
  pub fn is_proximity_reached(&self) -> bool {
    (self.interrupts & InterruptStatusRegister::PROXIMITY_MASK) != 0
  }

  /// Returns whether the ambient-light cancellation overflow interrupt flag is set.
  pub fn is_ambient_light_cancellation_overflowed(&self) -> bool {
    (self.interrupts & InterruptStatusRegister::AMBIENT_LIGHT_CANCELLATION_MASK) != 0
  }

  /// Returns whether the FIFO data-ready interrupt flag is set.
  pub fn is_data_ready(&self) -> bool {
    (self.interrupts & InterruptStatusRegister::DATA_READY_MASK) != 0
  }

  /// Returns whether the FIFO almost-full interrupt flag is set.
  pub fn is_almost_full(&self) -> bool {
    (self.interrupts & InterruptStatusRegister::ALMOST_FULL_MASK) != 0
  }

  /// Returns whether the die-temperature ready interrupt flag is set.
  pub fn is_temperature_ready(&self) -> bool {
    (self.interrupts2 & InterruptStatus2Register::TEMPERATURE_READY_MASK) != 0
  }
}

/// Interrupt sources that can be enabled on the sensor.
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interrupt {
  /// No interrupt source.
  None = 0x00,

  /// Enables interrupt generation when the proximity threshold is reached.
  Proximity = 0x01 << InterruptEnableRegister::PROXIMITY_POS,

  /// Enables interrupt generation on an ambient-light cancellation overflow.
  AmbientLightCancellation = 0x01 << InterruptEnableRegister::AMBIENT_LIGHT_CANCELLATION_POS,

  /// Enables interrupt generation when new FIFO data are available.
  DataReady = 0x01 << InterruptEnableRegister::DATA_READY_POS,

  /// Enables interrupt generation when the FIFO is almost full.
  AlmostFull = 0x01 << InterruptEnableRegister::ALMOST_FULL_POS,

  /// Enables interrupt generation when a die-temperature conversion is ready.
  TemperatureReady = 0x01
    << (InterruptEnable2Register::INTERRUPT_VALUES_POS
      + InterruptEnable2Register::TEMPERATURE_READY_POS),
}
