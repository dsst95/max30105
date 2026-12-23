//! Proximity interrupt configuration.
//!
//! The MAX30105 generates a proximity interrupt when the proximity detection
//! threshold is reached. This module provides access to the register that
//! stores that threshold.

use embedded_hal_async::i2c::I2c;

use crate::register::{ReadWriteRegister, Register, WritableRegister};

/// Register that stores the proximity interrupt threshold.
pub(crate) struct ProximityInterruptThresholdRegister;

impl Register for ProximityInterruptThresholdRegister {
  const ADDRESS: u8 = 0x30;
}

impl ProximityInterruptThresholdRegister {
  /// Sets the threshold that triggers a proximity interrupt.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the threshold write fails.
  pub(crate) async fn set_threshold<I2C: I2c>(
    i2c: &mut I2C,
    threshold: u8,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, threshold).await
  }
}

impl ReadWriteRegister for ProximityInterruptThresholdRegister {}
