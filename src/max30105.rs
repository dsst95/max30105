//! MAX30105 sensor driver.

use crate::{
  configuration::Configuration,
  register::{
    self, ReadWriteRegister, ReadableRegister, WritableRegister, interrupt::InterruptStatus,
  },
};
use embedded_hal_async::{delay::DelayNs, i2c::I2c};

/// Errors returned by the MAX30105 driver.
#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
  /// An I2C transaction failed.
  I2c(E),

  /// The connected device reported an unexpected part ID.
  WrongPartId {
    /// The expected part ID.
    expected: u8,

    /// The part ID reported by the device.
    actual: u8,
  },

  /// The sensor did not complete a command within the specified timeout.
  Timeout,
}

impl<E> From<E> for Error<E> {
  fn from(error: E) -> Self {
    Self::I2c(error)
  }
}

/// Async driver for a MAX30105 sensor.
///
/// The driver owns the I2C bus and delay provider used for sensor
/// configuration and control operations.
pub struct MAX30105<I2C: I2c, Delay: DelayNs> {
  pub(crate) i2c: I2C,
  delay: Delay,
  revision_id: Option<u8>,
}

impl<I2C: I2c, Delay: DelayNs> MAX30105<I2C, Delay> {
  /// The expected part ID for the MAX30105 sensor.
  const PART_ID: u8 = 0x15;

  /// Creates a new instance of the MAX30105 sensor driver.
  ///
  /// `i2c` is the sensor bus and `delay` is used for operations that require
  /// a timed wait.
  pub fn new(i2c: I2C, delay: Delay) -> Self {
    MAX30105 {
      i2c,
      delay,
      revision_id: None,
    }
  }

  /// Applies a sensor configuration.
  ///
  /// This resets the sensor before writing the configured register values.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if reset or any configuration register write fails.
  pub async fn configure<const N_INT: usize>(
    &mut self,
    config: &Configuration<N_INT>,
  ) -> Result<(), Error<I2C::Error>> {
    let part_id = register::mode::PartIDRegister::read_part_id(&mut self.i2c).await?;

    if Self::PART_ID != part_id {
      return Err(Error::WrongPartId {
        expected: Self::PART_ID,
        actual: part_id,
      });
    }

    self.revision_id =
      Some(register::mode::RevisionIDRegister::read_revision_id(&mut self.i2c).await?);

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

  /// Reads and returns the current interrupt status flags.
  ///
  /// The status is read from both interrupt status registers.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if reading either interrupt status register fails.
  pub async fn get_interrupt_status(&mut self) -> Result<InterruptStatus, I2C::Error> {
    let mut status = InterruptStatus::new();

    register::interrupt::InterruptStatusRegister::get_interrupts(&mut self.i2c, &mut status)
      .await?;

    register::interrupt::InterruptStatus2Register::get_interrupts(&mut self.i2c, &mut status)
      .await?;

    Ok(status)
  }

  /// Clears the FIFO by resetting its write pointer, overflow counter, and read pointer.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if resetting any of the three FIFO pointer registers fails.
  pub async fn clear_fifo(&mut self) -> Result<(), I2C::Error> {
    register::fifo::FIFOWritePointerRegister::write(&mut self.i2c, 0).await?;
    register::fifo::FIFOOverflowCounterRegister::write(&mut self.i2c, 0).await?;
    register::fifo::FIFOReadPointerRegister::write(&mut self.i2c, 0).await
  }

  pub async fn read_fifo_data(&mut self, timeout: u8) -> Result<u16, I2C::Error> {
    todo!()
  }

  /// Reads the die temperature in degrees Celsius in one shot waiting the timeout for operation to complete.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if reading the temperature registers fails or a timeout error if the conversion does
  /// not complete within the specified timeout.
  pub async fn get_temperature_polling(&mut self, timeout: u8) -> Result<f32, Error<I2C::Error>> {
    register::temperature::DieTemperatureConfigRegister::start_conversion(
      &mut self.i2c,
      &mut self.delay,
      timeout,
    )
    .await?;

    let integer = register::temperature::DieTemperatureIntegerRegister::read(&mut self.i2c).await?;
    let fraction =
      register::temperature::DieTemperatureFractionRegister::read(&mut self.i2c).await?;

    Ok(integer as f32 + (fraction as f32 / 16.0))
  }

  /// Reads the die temperature in degrees Fahrenheit in one shot waiting the timeout for operation to complete.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if reading the temperature registers fails or a timeout error if the conversion does
  /// not complete within the specified timeout.
  pub async fn get_temperature_fahrenheit_polling(
    &mut self,
    timeout: u8,
  ) -> Result<f32, Error<I2C::Error>> {
    let temperature = self.get_temperature_polling(timeout).await?;
    Ok(temperature * 9.0 / 5.0 + 32.0)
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

  /// Sets the red LED pulse amplitude.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the red LED amplitude register write fails.
  pub async fn set_red_led_pulse_amplitude(&mut self, amplitude: u8) -> Result<(), I2C::Error> {
    register::amplitude::LEDPulseAmplitudeRedRegister::set_pulse_amplitude(&mut self.i2c, amplitude)
      .await
  }

  /// Sets the infrared LED pulse amplitude.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the infrared LED amplitude register write fails.
  pub async fn set_ir_led_pulse_amplitude(&mut self, amplitude: u8) -> Result<(), I2C::Error> {
    register::amplitude::LEDPulseAmplitudeIRRegister::set_pulse_amplitude(&mut self.i2c, amplitude)
      .await
  }

  /// Sets the green LED pulse amplitude.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the green LED amplitude register write fails.
  pub async fn set_green_led_pulse_amplitude(&mut self, amplitude: u8) -> Result<(), I2C::Error> {
    register::amplitude::LEDPulseAmplitudeGreenRegister::set_pulse_amplitude(
      &mut self.i2c,
      amplitude,
    )
    .await
  }

  /// Sets the proximity-mode LED pulse amplitude.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the proximity amplitude register write fails.
  pub async fn set_proximity_pulse_amplitude(&mut self, amplitude: u8) -> Result<(), I2C::Error> {
    register::amplitude::ProximityPulseAmplitudeRegister::set_pulse_amplitude(
      &mut self.i2c,
      amplitude,
    )
    .await
  }

  /// Returns the revision ID of the connected sensor, if available.
  ///
  /// The revision ID is read during the [`configure`](Self::configure) method and stored for later retrieval.
  pub fn get_revision_id(&self) -> Option<u8> {
    self.revision_id
  }

  /// Returns the current FIFO write pointer value.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if reading the FIFO write pointer register fails.
  pub async fn get_write_pointer(&mut self) -> Result<u8, I2C::Error> {
    register::fifo::FIFOWritePointerRegister::read(&mut self.i2c).await
  }

  /// Returns the current FIFO overflow counter value.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if reading the FIFO read pointer register fails.
  pub async fn get_read_pointer(&mut self) -> Result<u8, I2C::Error> {
    register::fifo::FIFOReadPointerRegister::read(&mut self.i2c).await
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

  struct MockI2c {
    writes: RefCell<std::vec::Vec<(u8, std::vec::Vec<u8>)>>,
    reads: RefCell<std::vec::Vec<(u8, u8)>>,
    read_value: u8,
    part_id: u8,
    revision_id: u8,
    interrupt_status_1: u8,
    interrupt_status_2: u8,
    temperature_integer: u8,
    temperature_fraction: u8,
    temperature_config: u8,
    pending_read_register: Option<u8>,
  }

  impl Default for MockI2c {
    fn default() -> Self {
      Self {
        writes: RefCell::default(),
        reads: RefCell::default(),
        read_value: 0,
        part_id: 0x15,
        revision_id: 0x03,
        interrupt_status_1: 0,
        interrupt_status_2: 0,
        temperature_integer: 0,
        temperature_fraction: 0,
        temperature_config: 0x01,
        pending_read_register: None,
      }
    }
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
            if bytes.len() == 1 {
              self.pending_read_register = Some(bytes[0]);
              self.read_value = match bytes[0] {
                0xFF => self.part_id,
                0xFE => self.revision_id,
                0x00 => self.interrupt_status_1,
                0x01 => self.interrupt_status_2,
                0x1F => self.temperature_integer,
                0x20 => self.temperature_fraction,
                0x21 => self.temperature_config,
                _ => 0,
              };
            } else {
              self.writes.borrow_mut().push((address, bytes.to_vec()));
            }
          }
          Operation::Read(bytes) => {
            if let Some(register) = self.pending_read_register.take() {
              self.reads.borrow_mut().push((address, register));
            }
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
        [(0x57, std::vec![0x09, 0x40])]
      );
      assert_eq!(sensor.i2c.reads.borrow().as_slice(), [(0x57, 0x09)]);
    });
  }

  #[test]
  fn clear_fifo_resets_fifo_pointer_registers() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);

      sensor.clear_fifo().await.unwrap();
      assert_eq!(
        sensor.i2c.writes.borrow().as_slice(),
        [
          (0x57, std::vec![0x04, 0x00]),
          (0x57, std::vec![0x05, 0x00]),
          (0x57, std::vec![0x06, 0x00]),
        ]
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
        [(0x57, std::vec![0x09, 0x80])]
      );
      assert_eq!(sensor.i2c.reads.borrow().as_slice(), [(0x57, 0x09)]);
    });
  }

  #[test]
  fn wakeup_writes_expected_register_values() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);

      sensor.wakeup().await.unwrap();
      assert_eq!(
        sensor.i2c.writes.borrow().as_slice(),
        [(0x57, std::vec![0x09, 0x00])]
      );
      assert_eq!(sensor.i2c.reads.borrow().as_slice(), [(0x57, 0x09)]);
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
        [(0x57, std::vec![0x08, 0x01])]
      );
      assert_eq!(sensor.i2c.reads.borrow().as_slice(), [(0x57, 0x08)]);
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
  fn set_led_pulse_amplitudes_write_expected_register_values() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(MockI2c::default(), MockDelay);

      sensor.set_red_led_pulse_amplitude(0x11).await.unwrap();
      sensor.set_ir_led_pulse_amplitude(0x22).await.unwrap();
      sensor.set_green_led_pulse_amplitude(0x33).await.unwrap();
      sensor.set_proximity_pulse_amplitude(0x44).await.unwrap();

      assert_eq!(
        sensor.i2c.writes.borrow().as_slice(),
        [
          (0x57, std::vec![0x0C, 0x11]),
          (0x57, std::vec![0x0D, 0x22]),
          (0x57, std::vec![0x0E, 0x33]),
          (0x57, std::vec![0x10, 0x44]),
        ]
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
    assert_eq!(
      sensor.i2c.reads.borrow().as_slice(),
      [(0x57, 0xFF), (0x57, 0xFE), (0x57, 0x09)]
    );
  }

  #[test]
  fn revision_id_is_unavailable_before_configuration() {
    let sensor = MAX30105::new(MockI2c::default(), MockDelay);

    assert_eq!(sensor.get_revision_id(), None);
  }

  #[test]
  fn revision_id_is_available_after_configuration() {
    let mut sensor = MAX30105::new(
      MockI2c {
        revision_id: 0xA5,
        ..MockI2c::default()
      },
      MockDelay,
    );
    let config = Configuration::default();

    futures::executor::block_on(sensor.configure(&config)).unwrap();

    assert_eq!(sensor.get_revision_id(), Some(0xA5));
  }

  #[test]
  fn get_temperature_polling_reads_celsius() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(
        MockI2c {
          temperature_integer: 25,
          temperature_fraction: 8,
          ..MockI2c::default()
        },
        MockDelay,
      );

      let temperature = sensor.get_temperature_polling(1).await.unwrap();

      assert!((temperature - 25.5).abs() < 0.001);
    });
  }

  #[test]
  fn get_temperature_fahrenheit_polling_reads_fahrenheit() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(
        MockI2c {
          temperature_integer: 25,
          temperature_fraction: 8,
          ..MockI2c::default()
        },
        MockDelay,
      );

      let temperature = sensor.get_temperature_fahrenheit_polling(1).await.unwrap();

      assert!((temperature - 77.9).abs() < 0.001);
    });
  }

  #[test]
  fn get_temperature_polling_times_out_when_conversion_does_not_complete() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(
        MockI2c {
          temperature_config: 0,
          ..MockI2c::default()
        },
        MockDelay,
      );

      let result = sensor.get_temperature_polling(1).await;

      assert_eq!(result, Err(Error::Timeout));
    });
  }

  #[test]
  fn get_interrupts_returns_status_from_sensor() {
    futures::executor::block_on(async {
      let mut sensor = MAX30105::new(
        MockI2c {
          interrupt_status_1: 0xF1,
          interrupt_status_2: 0x02,
          ..MockI2c::default()
        },
        MockDelay,
      );
      let status_before = sensor.get_interrupt_status().await.unwrap();

      sensor.i2c.interrupt_status_1 = 0;
      sensor.i2c.interrupt_status_2 = 0;
      let status = sensor.get_interrupt_status().await.unwrap();

      assert!(status_before.is_power_ready());
      assert!(status_before.is_proximity_reached());
      assert!(status_before.is_ambient_light_cancellation_overflowed());
      assert!(status_before.is_data_ready());
      assert!(status_before.is_almost_full());
      assert!(status_before.is_temperature_ready());
      assert!(!status.is_power_ready());
      assert!(!status.is_proximity_reached());
      assert!(!status.is_ambient_light_cancellation_overflowed());
      assert!(!status.is_data_ready());
      assert!(!status.is_almost_full());
      assert!(!status.is_temperature_ready());
    });
  }

  #[test]
  fn configure_rejects_wrong_part_id() {
    let mut sensor = MAX30105::new(
      MockI2c {
        part_id: 0x14,
        ..MockI2c::default()
      },
      MockDelay,
    );
    let config = Configuration::default();

    let result = futures::executor::block_on(sensor.configure(&config));

    assert_eq!(
      result,
      Err(Error::WrongPartId {
        expected: 0x15,
        actual: 0x14,
      })
    );
    assert_eq!(sensor.i2c.reads.borrow().as_slice(), [(0x57, 0xFF)]);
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
      assert_eq!(config.adc_range, crate::register::mode::AdcRange::Range2048);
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
      assert_eq!(
        sensor.i2c.reads.borrow().as_slice(),
        [(0x57, 0xFF), (0x57, 0xFE), (0x57, 0x09)]
      );
    });
  }
}
