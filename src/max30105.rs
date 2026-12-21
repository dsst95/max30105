//! MAX30105 sensor driver.

use crate::{configuration::Configuration, register, register::ReadWriteRegister};
use embedded_hal_async::{delay::DelayNs, i2c::I2c};

/// Async driver for a MAX30105 sensor.
///
/// The driver owns the I2C bus and delay provider used for sensor
/// configuration and control operations.
pub struct MAX30105<I2C: I2c, Delay: DelayNs> {
  pub(crate) i2c: I2C,
  delay: Delay,
}

impl<I2C: I2c, Delay: DelayNs> MAX30105<I2C, Delay> {
  /// Creates a new instance of the MAX30105 sensor driver.
  ///
  /// `i2c` is the sensor bus and `delay` is used for operations that require
  /// a timed wait.
  pub fn new(i2c: I2C, delay: Delay) -> Self {
    MAX30105 { i2c, delay }
  }

  /// Applies a sensor configuration.
  ///
  /// This resets the sensor before writing the configured register values.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if reset or any configuration register write fails.
  pub async fn configure<const N: usize>(
    &mut self,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    self.reset().await?;

    register::fifo::FIFOConfigurationRegister::configure(&mut self.i2c, config).await?;
    register::mode::ModeConfigurationRegister::configure(&mut self.i2c, config).await?;
    register::mode::SpO2ConfigurationRegister::configure(&mut self.i2c, config).await?;
    register::mode::MultiLEDModeControlRegister::configure(&mut self.i2c, config).await?;
    register::mode::MultiLEDModeControl2Register::configure(&mut self.i2c, config).await?;
    register::proximity::ProximityInterruptThresholdRegister::configure(&mut self.i2c, config)
      .await?;
    register::amplitude::LEDPulseAmplitudeRedRegister::configure(&mut self.i2c, config).await?;
    register::amplitude::LEDPulseAmplitudeIRRegister::configure(&mut self.i2c, config).await?;
    register::amplitude::LEDPulseAmplitudeGreenRegister::configure(&mut self.i2c, config).await?;
    register::amplitude::ProximityPulseAmplitudeRegister::configure(&mut self.i2c, config).await?;
    register::interrupt::InterruptEnableRegister::configure(&mut self.i2c, config).await?;
    register::interrupt::InterruptEnable2Register::configure(&mut self.i2c, config).await?;

    register::fifo::FIFOWritePointerRegister::configure(&mut self.i2c, config).await?;
    register::fifo::FIFOOverflowCounterRegister::configure(&mut self.i2c, config).await?;
    register::fifo::FIFOReadPointerRegister::configure(&mut self.i2c, config).await?;

    Ok(())
  }

  /// Resets the sensor.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the reset request write fails.
  pub async fn reset(&mut self) -> Result<(), I2C::Error> {
    register::mode::ModeConfigurationRegister::reset(&mut self.i2c, &mut self.delay).await
  }

  /// Places the sensor in shutdown mode.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the shutdown register write fails.
  pub async fn shutdown(&mut self) -> Result<(), I2C::Error> {
    register::mode::ModeConfigurationRegister::shutdown(&mut self.i2c).await
  }

  /// Wakes the sensor from shutdown mode.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the wake-up register write fails.
  pub async fn wakeup(&mut self) -> Result<(), I2C::Error> {
    register::mode::ModeConfigurationRegister::wakeup(&mut self.i2c).await
  }

  /// Sets the number of samples that trigger an almost-full FIFO interrupt.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the FIFO configuration write fails.
  pub async fn set_almost_full_samples(
    &mut self,
    samples: register::fifo::FifoAlmostFullSamples,
  ) -> Result<(), I2C::Error> {
    register::fifo::FIFOConfigurationRegister::set_almost_full_samples(&mut self.i2c, samples).await
  }

  /// Sets the proximity interrupt threshold.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the threshold register write fails.
  pub async fn set_proximity_interrupt_threshold(
    &mut self,
    threshold: u8,
  ) -> Result<(), I2C::Error> {
    register::proximity::ProximityInterruptThresholdRegister::set_threshold(
      &mut self.i2c,
      threshold,
    )
    .await
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::configuration::Configuration;
  use core::cell::RefCell;
  use embedded_hal_async::delay::DelayNs;
  use embedded_hal_async::i2c::{I2c, Operation};

  #[derive(Default)]
  struct MockDelay;

  impl DelayNs for MockDelay {
    async fn delay_ns(&mut self, _ns: u32) {}
  }

  #[derive(Default)]
  struct MockI2c {
    writes: RefCell<std::vec::Vec<(u8, std::vec::Vec<u8>)>>,
    read_value: u8,
  }

  impl embedded_hal_async::i2c::ErrorType for MockI2c {
    type Error = core::convert::Infallible;
  }

  impl I2c for MockI2c {
    async fn transaction(
      &mut self,
      address: u8,
      operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
      for operation in operations {
        match operation {
          Operation::Write(bytes) => {
            self.writes.borrow_mut().push((address, bytes.to_vec()));
          }
          Operation::Read(bytes) => {
            bytes.fill(self.read_value);
          }
        }
      }

      Ok(())
    }
  }

  #[test]
  fn reset_writes_expected_register_values() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);

      sensor.reset().await.unwrap();
      assert_eq!(
        sensor.i2c.writes.borrow().as_slice(),
        [(0x57, std::vec![0x09]), (0x57, std::vec![0x09, 0x40])]
      );
    });
  }

  #[test]
  fn shutdown_writes_expected_register_values() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);

      sensor.shutdown().await.unwrap();
      assert_eq!(
        sensor.i2c.writes.borrow().as_slice(),
        [(0x57, std::vec![0x09]), (0x57, std::vec![0x09, 0x80])]
      );
    });
  }

  #[test]
  fn wakeup_writes_expected_register_values() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);

      sensor.wakeup().await.unwrap();
      assert_eq!(
        sensor.i2c.writes.borrow().as_slice(),
        [(0x57, std::vec![0x09]), (0x57, std::vec![0x09, 0x00])]
      );
    });
  }

  #[test]
  fn set_almost_full_samples_writes_expected_register_values() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);

      sensor
        .set_almost_full_samples(register::fifo::FifoAlmostFullSamples::ThirtyOne)
        .await
        .unwrap();
      assert_eq!(
        sensor.i2c.writes.borrow().as_slice(),
        [(0x57, std::vec![0x08]), (0x57, std::vec![0x08, 0x01])]
      );
    });
  }

  #[test]
  fn set_proximity_interrupt_threshold_writes_expected_register_values() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);

      sensor
        .set_proximity_interrupt_threshold(0xA5)
        .await
        .unwrap();
      assert_eq!(
        sensor.i2c.writes.borrow().as_slice(),
        [(0x57, std::vec![0x30, 0xA5])]
      );
    });
  }

  #[test]
  fn configure_writes_expected_register_values() {
    let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);
    let config = Configuration::<3> {
      interrupts: [
        crate::register::interrupt::Interrupt::DataReady,
        crate::register::interrupt::Interrupt::AlmostFull,
        crate::register::interrupt::Interrupt::TemperatureReady,
      ],
      sample_averaging: crate::register::fifo::SampleAveraging::Four,
      rollover_enabled: true,
      mode: crate::register::mode::Mode::Multi,
      adc_range: crate::register::mode::AdcRange::Range4096,
      sample_rate: crate::register::mode::SampleRate::SamplesPerSecond50,
      pulse_width: crate::register::mode::PulseWidth::Microseconds118,
      pulse_amplitude: 0x23,
    };

    futures::executor::block_on(sensor.configure(&config)).unwrap();

    let writes = sensor.i2c.writes.borrow().clone();
    let expected = std::vec![
      (0x57, std::vec![0x09]),
      (0x57, std::vec![0x09, 0x40]),
      (0x57, std::vec![0x08, 0x50]),
      (0x57, std::vec![0x09, 0x07]),
      (0x57, std::vec![0x0A, 0x21]),
      (0x57, std::vec![0x11, 0x21]),
      (0x57, std::vec![0x12, 0x03]),
      (0x57, std::vec![0x0C, 0x23]),
      (0x57, std::vec![0x0D, 0x23]),
      (0x57, std::vec![0x0E, 0x23]),
      (0x57, std::vec![0x10, 0x23]),
      (0x57, std::vec![0x02, 0xC0]),
      (0x57, std::vec![0x03, 0x02]),
      (0x57, std::vec![0x04, 0x00]),
      (0x57, std::vec![0x05, 0x00]),
      (0x57, std::vec![0x06, 0x00]),
    ];

    assert_eq!(writes, expected);
  }

  #[test]
  fn default_configuration_has_expected_values() {
    futures::executor::block_on(async {
      let config = Configuration::default();

      assert!(config.interrupts.is_empty());
      assert_eq!(
        config.sample_averaging,
        crate::register::fifo::SampleAveraging::None
      );
      assert!(!config.rollover_enabled);
      assert_eq!(config.mode, crate::register::mode::Mode::ParticleSensingOne);
      assert_eq!(
        config.adc_range,
        crate::register::mode::AdcRange::Range2048
      );
      assert_eq!(
        config.sample_rate,
        crate::register::mode::SampleRate::SamplesPerSecond50
      );
      assert_eq!(
        config.pulse_width,
        crate::register::mode::PulseWidth::Microseconds69
      );
      assert_eq!(config.pulse_amplitude, 0);

      let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);
      sensor.configure(&config).await.unwrap();

      assert_eq!(
        sensor.i2c.writes.borrow().as_slice(),
        [
          (0x57, std::vec![0x09]),
          (0x57, std::vec![0x09, 0x40]),
          (0x57, std::vec![0x08, 0x00]),
          (0x57, std::vec![0x09, 0x02]),
          (0x57, std::vec![0x0A, 0x00]),
          (0x57, std::vec![0x11, 0x01]),
          (0x57, std::vec![0x0C, 0x00]),
          (0x57, std::vec![0x0D, 0x00]),
          (0x57, std::vec![0x0E, 0x00]),
          (0x57, std::vec![0x10, 0x00]),
          (0x57, std::vec![0x02, 0x00]),
          (0x57, std::vec![0x03, 0x00]),
          (0x57, std::vec![0x04, 0x00]),
          (0x57, std::vec![0x05, 0x00]),
          (0x57, std::vec![0x06, 0x00]),
        ]
      );
    });
  }
}
