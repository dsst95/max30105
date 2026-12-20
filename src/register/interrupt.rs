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
  const AMBIENT_LIGHT_CANCELLATION_POS: u8 = 5;
  const DATA_READY_POS: u8 = 6;
  const ALMOST_FULL_POS: u8 = 7;
}

impl Register for InterruptStatusRegister {
  const ADDRESS: u8 = 0x00;
}

impl ReadableRegister for InterruptStatusRegister {}

impl InterruptStatus2Register {
  const INTERRUPT_VALUES_POS: u8 = 8;
  const TEMPERATURE_READY_POS: u8 = 1;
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

/// Interrupt status conditions reported by the sensor.
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterruptStatus {
  /// No interrupt status condition.
  None = 0x00,

  /// The sensor has completed its power-on reset.
  PowerReady = 0x01,

  /// The proximity threshold has been reached.
  Proximity = 0x01 << InterruptStatusRegister::PROXIMITY_POS,

  /// An ambient-light cancellation overflow has occurred.
  AmbientLightCancellation = 0x01 << InterruptStatusRegister::AMBIENT_LIGHT_CANCELLATION_POS,

  /// New FIFO data are available.
  DataReady = 0x01 << InterruptStatusRegister::DATA_READY_POS,

  /// The FIFO is almost full.
  AlmostFull = 0x01 << InterruptStatusRegister::ALMOST_FULL_POS,

  /// A die-temperature conversion is ready.
  TemperatureReady = 0x01
    << (InterruptStatus2Register::INTERRUPT_VALUES_POS
      + InterruptStatus2Register::TEMPERATURE_READY_POS),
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
