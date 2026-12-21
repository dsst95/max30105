use embedded_hal_async::{delay::DelayNs, i2c::I2c};

use crate::MAX30105;

pub struct Oxymetry<I2C: I2c, Delay: DelayNs> {
  sensor: MAX30105<I2C, Delay>,
}

impl<I2C: I2c, Delay: DelayNs> Oxymetry<I2C, Delay> {
  /// Creates a new instance of the MAX30105 driver.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the sensor reset fails.
  pub async fn new(i2c: I2C, delay: Delay) -> Result<Self, I2C::Error> {
    let sensor = MAX30105::new(i2c, delay);

    // TODO: Configure the sensor for oxymetry mode.
    // This may involve setting the appropriate mode, sample averaging, and other configurations specific to oxymetry.
    // Add a possibility to add additional configuration parameters to the `new` method if needed.

    /// TODO: Add methods for reading oxymetry data, configuring the sensor, and handling interrupts as needed
    Ok(Self { sensor })
  }
}
