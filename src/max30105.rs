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

    register::fifo::FIFOWritePointerRegister::configure(&mut self.i2c, config).await?;
    register::fifo::FIFOOverflowCounterRegister::configure(&mut self.i2c, config).await?;
    register::fifo::FIFOReadPointerRegister::configure(&mut self.i2c, config).await?;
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
  use crate::register::ReadWriteRegister;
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
        if let Operation::Write(bytes) = operation {
          self.writes.borrow_mut().push((address, bytes.to_vec()));
        }
      }

      Ok(())
    }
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
    ];

    assert_eq!(writes, expected);
  }

  #[test]
  fn all_config_values_write_expected_register_values() {
    futures::executor::block_on(async {
      let mock = &mut MockI2c::default();

      let sample_averaging = [
        (crate::register::fifo::SampleAveraging::None, 0x00),
        (crate::register::fifo::SampleAveraging::Two, 0x01),
        (crate::register::fifo::SampleAveraging::Four, 0x02),
        (crate::register::fifo::SampleAveraging::Eight, 0x03),
        (crate::register::fifo::SampleAveraging::Sixteen, 0x04),
        (crate::register::fifo::SampleAveraging::ThirtyTwo, 0x05),
      ];

      for (averaging, averaging_value) in sample_averaging {
        for rollover_enabled in [false, true] {
          let mut config = Configuration::<0>::default();
          config.sample_averaging = averaging;
          config.rollover_enabled = rollover_enabled;

          mock.writes.borrow_mut().clear();
          register::fifo::FIFOConfigurationRegister::configure(mock, &config)
            .await
            .unwrap();

          let expected = (averaging_value << 5) | (u8::from(rollover_enabled) << 4);
          assert_eq!(
            mock.writes.borrow().as_slice(),
            [(0x57, std::vec![0x08, expected])]
          );
        }
      }

      let adc_ranges = [
        (crate::register::mode::AdcRange::Range2048, 0x00),
        (crate::register::mode::AdcRange::Range4096, 0x01),
        (crate::register::mode::AdcRange::Range8192, 0x02),
        (crate::register::mode::AdcRange::Range16384, 0x03),
      ];
      let sample_rates = [
        (crate::register::mode::SampleRate::SamplesPerSecond50, 0x00),
        (crate::register::mode::SampleRate::SamplesPerSecond100, 0x01),
        (crate::register::mode::SampleRate::SamplesPerSecond200, 0x02),
        (crate::register::mode::SampleRate::SamplesPerSecond400, 0x03),
        (crate::register::mode::SampleRate::SamplesPerSecond800, 0x04),
        (
          crate::register::mode::SampleRate::SamplesPerSecond1000,
          0x05,
        ),
        (
          crate::register::mode::SampleRate::SamplesPerSecond1600,
          0x06,
        ),
        (
          crate::register::mode::SampleRate::SamplesPerSecond3200,
          0x07,
        ),
      ];
      let pulse_widths = [
        (crate::register::mode::PulseWidth::Microseconds69, 0x00),
        (crate::register::mode::PulseWidth::Microseconds118, 0x01),
        (crate::register::mode::PulseWidth::Microseconds215, 0x02),
        (crate::register::mode::PulseWidth::Microseconds411, 0x03),
      ];

      for (adc_range, adc_range_value) in adc_ranges {
        for (sample_rate, sample_rate_value) in sample_rates {
          for (pulse_width, pulse_width_value) in pulse_widths {
            let mut config = Configuration::<0>::default();
            config.adc_range = adc_range;
            config.sample_rate = sample_rate;
            config.pulse_width = pulse_width;

            mock.writes.borrow_mut().clear();
            register::mode::SpO2ConfigurationRegister::configure(mock, &config)
              .await
              .unwrap();

            let expected = adc_range_value << 5 | sample_rate_value << 2 | pulse_width_value;
            assert_eq!(
              mock.writes.borrow().as_slice(),
              [(0x57, std::vec![0x0A, expected])]
            );
          }
        }
      }

      let modes = [
        (crate::register::mode::Mode::ParticleSensingOne, 0x02),
        (crate::register::mode::Mode::ParticleSensingTwo, 0x03),
        (crate::register::mode::Mode::Multi, 0x07),
      ];
      for (mode, expected) in modes {
        let mut config = Configuration::<0>::default();
        config.mode = mode;

        mock.writes.borrow_mut().clear();
        register::mode::ModeConfigurationRegister::configure(mock, &config)
          .await
          .unwrap();

        assert_eq!(
          mock.writes.borrow().as_slice(),
          [(0x57, std::vec![0x09, expected])]
        );
      }

      for pulse_amplitude in u8::MIN..=u8::MAX {
        let mut config = Configuration::<0>::default();
        config.pulse_amplitude = pulse_amplitude;

        for register_address in [0x0C, 0x0D, 0x0E, 0x10] {
          mock.writes.borrow_mut().clear();
          match register_address {
            0x0C => register::amplitude::LEDPulseAmplitudeRedRegister::configure(mock, &config)
              .await
              .unwrap(),
            0x0D => register::amplitude::LEDPulseAmplitudeIRRegister::configure(mock, &config)
              .await
              .unwrap(),
            0x0E => register::amplitude::LEDPulseAmplitudeGreenRegister::configure(mock, &config)
              .await
              .unwrap(),
            0x10 => register::amplitude::ProximityPulseAmplitudeRegister::configure(mock, &config)
              .await
              .unwrap(),
            _ => unreachable!(),
          }
          assert_eq!(
            mock.writes.borrow().as_slice(),
            [(0x57, std::vec![register_address, pulse_amplitude])]
          );
        }
      }

      let interrupts = [
        crate::register::interrupt::Interrupt::None,
        crate::register::interrupt::Interrupt::Proximity,
        crate::register::interrupt::Interrupt::AmbientLightCancellation,
        crate::register::interrupt::Interrupt::DataReady,
        crate::register::interrupt::Interrupt::AlmostFull,
        crate::register::interrupt::Interrupt::TemperatureReady,
      ];
      for interrupt in interrupts {
        let config = &Configuration::<1> {
          interrupts: [interrupt],
          sample_averaging: crate::register::fifo::SampleAveraging::None,
          rollover_enabled: false,
          mode: crate::register::mode::Mode::ParticleSensingOne,
          adc_range: crate::register::mode::AdcRange::Range2048,
          sample_rate: crate::register::mode::SampleRate::SamplesPerSecond50,
          pulse_width: crate::register::mode::PulseWidth::Microseconds69,
          pulse_amplitude: 0,
        };
        let enabled = interrupt as u16;

        mock.writes.borrow_mut().clear();
        register::interrupt::InterruptEnableRegister::configure(mock, config)
          .await
          .unwrap();
        assert_eq!(
          mock.writes.borrow().as_slice(),
          [(0x57, std::vec![0x02, enabled as u8])]
        );

        mock.writes.borrow_mut().clear();
        register::interrupt::InterruptEnable2Register::configure(mock, config)
          .await
          .unwrap();
        assert_eq!(
          mock.writes.borrow().as_slice(),
          [(0x57, std::vec![0x03, (enabled >> 8) as u8])]
        );
      }
    });
  }
}
