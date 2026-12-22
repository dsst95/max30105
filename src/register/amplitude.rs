//! LED and proximity pulse-amplitude registers.
//!
//! Each register stores an 8-bit current setting for one of the sensor's
//! emitters. Configuration writes the same [`pulse_amplitude`](Configuration::pulse_amplitude)
//! value to all pulse-amplitude registers.

use embedded_hal_async::i2c::I2c;

use crate::configuration::Configuration;
use crate::register::{ReadWriteRegister, Register, WritableRegister};

/// Red LED pulse-amplitude register.
pub(crate) struct LEDPulseAmplitudeRedRegister;

impl LEDPulseAmplitudeRedRegister {
  /// Sets the red LED pulse amplitude.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the write fails.
  pub(crate) async fn set_pulse_amplitude<I2C: I2c>(
    i2c: &mut I2C,
    amplitude: u8,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, amplitude).await
  }
}

/// Infrared LED pulse-amplitude register.
pub(crate) struct LEDPulseAmplitudeIRRegister;

impl LEDPulseAmplitudeIRRegister {
  /// Sets the infrared LED pulse amplitude.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the write fails.
  pub(crate) async fn set_pulse_amplitude<I2C: I2c>(
    i2c: &mut I2C,
    amplitude: u8,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, amplitude).await
  }
}

/// Green LED pulse-amplitude register.
pub(crate) struct LEDPulseAmplitudeGreenRegister;

impl LEDPulseAmplitudeGreenRegister {
  /// Sets the green LED pulse amplitude.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the write fails.
  pub(crate) async fn set_pulse_amplitude<I2C: I2c>(
    i2c: &mut I2C,
    amplitude: u8,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, amplitude).await
  }
}

/// Proximity-mode LED pulse-amplitude register.
pub(crate) struct ProximityPulseAmplitudeRegister;

impl ProximityPulseAmplitudeRegister {
  /// Sets the proximity-mode LED pulse amplitude.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the write fails.
  pub(crate) async fn set_pulse_amplitude<I2C: I2c>(
    i2c: &mut I2C,
    amplitude: u8,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, amplitude).await
  }
}

impl Register for LEDPulseAmplitudeRedRegister {
  const ADDRESS: u8 = 0x0C;
}

impl ReadWriteRegister for LEDPulseAmplitudeRedRegister {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, config.pulse_amplitude).await
  }
}

impl Register for LEDPulseAmplitudeIRRegister {
  const ADDRESS: u8 = 0x0D;
}

impl ReadWriteRegister for LEDPulseAmplitudeIRRegister {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, config.pulse_amplitude).await
  }
}

impl Register for LEDPulseAmplitudeGreenRegister {
  const ADDRESS: u8 = 0x0E;
}

impl ReadWriteRegister for LEDPulseAmplitudeGreenRegister {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, config.pulse_amplitude).await
  }
}

impl Register for ProximityPulseAmplitudeRegister {
  const ADDRESS: u8 = 0x10;
}

impl ReadWriteRegister for ProximityPulseAmplitudeRegister {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, config.pulse_amplitude).await
  }
}
