//! Die-temperature registers.
//!
//! Reading the integer and fractional registers reports the result of the most
//! recent temperature conversion. Writing the temperature configuration
//! register starts a conversion.

use embedded_hal_async::{delay::DelayNs, i2c::I2c};

use crate::{
  max30105::Error,
  register::{HIGH_VALUE, ReadWriteRegister, ReadableRegister, Register, WritableRegister},
};

/// The die temperature integer register.
///
/// This register contains the signed integer portion of the die temperature
/// in degrees Celsius.
pub(crate) struct DieTemperatureIntegerRegister;

/// The die temperature fraction register.
///
/// This register contains the fractional portion of the die temperature in
/// increments of one sixteenth degree Celsius.
pub(crate) struct DieTemperatureFractionRegister;

/// The die temperature configuration register.
///
/// Setting bit 0 starts a single die-temperature conversion. Bit 1 indicates
/// when a conversion is ready.
pub(crate) struct DieTemperatureConfigRegister;

impl Register for DieTemperatureIntegerRegister {
  const ADDRESS: u8 = 0x1F;
}

impl ReadableRegister for DieTemperatureIntegerRegister {}

impl Register for DieTemperatureFractionRegister {
  const ADDRESS: u8 = 0x20;
}

impl ReadableRegister for DieTemperatureFractionRegister {}

impl Register for DieTemperatureConfigRegister {
  const ADDRESS: u8 = 0x21;
}

impl ReadWriteRegister for DieTemperatureConfigRegister {}

impl DieTemperatureConfigRegister {
  #[inline]
  pub(crate) async fn start_conversion<I2C: I2c, Delay: DelayNs>(
    i2c: &mut I2C,
    delay: &mut Delay,
    timeout: u8,
  ) -> Result<(), Error<I2C::Error>> {
    Self::write(i2c, HIGH_VALUE).await?;

    let mut elapsed = 0;
    while elapsed < timeout {
      let config = Self::read(i2c).await?;
      if (config & HIGH_VALUE) != 0 {
        break;
      }

      delay.delay_ms(1).await;
      elapsed += 1;
    }

    if elapsed >= timeout {
      return Err(Error::Timeout);
    }

    Ok(())
  }
}
