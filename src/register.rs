//! Device register definitions and I2C register-access helpers.
//!
//! Registers are represented by marker types that implement one or more of
//! [`Register`], [`ReadableRegister`], [`WritableRegister`], and
//! [`ReadWriteRegister`]. The sensor is accessed at the fixed I2C address
//! defined by [`DEVICE_ADDRESS`].

use crate::configuration::Configuration;
use embedded_hal_async::i2c::I2c;

/// The MAX30105 7-bit I2C device address.
const DEVICE_ADDRESS: u8 = 0x57;

/// Base trait for a MAX30105 register.
///
/// Implementations provide the register's I2C address through [`ADDRESS`](Register::ADDRESS).
pub(crate) trait Register {
  /// The register's I2C address.
  const ADDRESS: u8;
}

/// Register access for registers that can be read.
pub(crate) trait ReadableRegister: Register {
  /// Reads the register's 8-bit value.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the register read fails.
  #[inline]
  async fn read<I2C: I2c>(i2c: &mut I2C) -> Result<u8, I2C::Error> {
    let mut buffer = [0u8; 1];

    i2c
      .write_read(DEVICE_ADDRESS, &[Self::ADDRESS], &mut buffer)
      .await?;

    Ok(buffer[0])
  }
}

/// Register access for registers that can be written.
pub(crate) trait WritableRegister: Register {
  /// Writes an 8-bit value to the register.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the register write fails.
  #[inline]
  async fn write<I2C: I2c>(i2c: &mut I2C, value: u8) -> Result<(), I2C::Error> {
    i2c.write(DEVICE_ADDRESS, &[Self::ADDRESS, value]).await
  }
}

/// Register access for registers that support both read and write operations.
///
/// Implementations may override [`configure`](ReadWriteRegister::configure) to
/// apply register-specific configuration.
pub(crate) trait ReadWriteRegister: ReadableRegister + WritableRegister {
  /// Applies configuration to this register.
  ///
  /// The default implementation does nothing.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if an implementation performs a failed I/O operation.
  #[inline]
  async fn configure<I2C: I2c, const N: usize>(
    _i2c: &mut I2C,
    _config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    Ok(())
  }

  /// Updates a bit field while preserving all other register bits.
  ///
  /// `field_mask` identifies the bits occupied by the field and
  /// `field_position` is the number of positions by which `value` is shifted.
  /// The caller is responsible for providing a mask and position that describe
  /// the same field.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the read or write operation fails.
  #[inline]
  async fn write_at_field<I2C: I2c>(
    i2c: &mut I2C,
    field_mask: u8,
    field_position: u8,
    value: u8,
  ) -> Result<(), I2C::Error> {
    let masked_current_value = Self::read(i2c).await? & !field_mask;
    Self::write(i2c, masked_current_value | (value << field_position)).await
  }
}

/// Blanket read support for every read/write register.
impl<T: ReadWriteRegister> ReadableRegister for T {}

/// Blanket write support for every read/write register.
impl<T: ReadWriteRegister> WritableRegister for T {}

/// Numeric representation of a disabled or low logical value.
pub(crate) const LOW_VALUE: u8 = 0x00;

/// Numeric representation of an enabled or high logical value.
pub(crate) const HIGH_VALUE: u8 = 0x01;

/// LED pulse-amplitude registers.
pub mod amplitude;

/// FIFO registers and their configuration enums.
pub mod fifo;

/// Interrupt registers and their configuration enums.
pub mod interrupt;

/// Mode and operating-state registers and their configuration enums.
pub mod mode;

/// Proximity registers.
pub mod proximity;

/// Temperature registers.
pub mod temperature;
