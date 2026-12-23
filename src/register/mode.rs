//! Mode, acquisition, identification, and LED-slot registers.
//!
//! These registers select the MAX30105 operating mode and particle-sensing
//! acquisition settings, control reset and shutdown behavior, and identify the
//! connected device.

use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::I2c;

use crate::configuration::Configuration;
use crate::register::{
  HIGH_VALUE, LOW_VALUE, ReadWriteRegister, ReadableRegister, Register, WritableRegister,
};

/// Mode configuration register.
pub(crate) struct ModeConfigurationRegister;

/// SpO2 acquisition configuration register.
pub(crate) struct SpO2ConfigurationRegister;

/// Multi-LED mode control register for slots 1 and 2.
pub(crate) struct MultiLEDModeControlRegister;

/// Multi-LED mode control register for slot 3 and 4.
pub(crate) struct MultiLEDModeControl2Register;

/// Revision identification register.
pub(crate) struct RevisionIDRegister;

/// Part identification register.
pub(crate) struct PartIDRegister;

impl Register for ModeConfigurationRegister {
  const ADDRESS: u8 = 0x09;
}

impl ReadWriteRegister for ModeConfigurationRegister {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    Self::write(i2c, config.mode as u8).await
  }
}

impl ModeConfigurationRegister {
  const RESET_MASK: u8 = 0x40;
  const RESET_POSITION: u8 = 6;
  const SHUTDOWN_MASK: u8 = 0x80;
  const SHUTDOWN_POSITION: u8 = 7;

  /// Resets the sensor and waits for the reset delay.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the reset request write fails.
  pub(crate) async fn reset<I2C: I2c, Delay: DelayNs>(
    i2c: &mut I2C,
    delay: &mut Delay,
  ) -> Result<(), I2C::Error> {
    Self::write_at_field(i2c, Self::RESET_MASK, Self::RESET_POSITION, HIGH_VALUE).await?;
    delay.delay_ms(100).await;

    Ok(())
  }

  /// Places the sensor in shutdown mode.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the shutdown register write fails.
  pub(crate) async fn shutdown<I2C: I2c>(i2c: &mut I2C) -> Result<(), I2C::Error> {
    Self::write_at_field(
      i2c,
      Self::SHUTDOWN_MASK,
      Self::SHUTDOWN_POSITION,
      HIGH_VALUE,
    )
    .await
  }

  /// Wakes the sensor from shutdown mode.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the wake-up register write fails.
  pub(crate) async fn wakeup<I2C: I2c>(i2c: &mut I2C) -> Result<(), I2C::Error> {
    Self::write_at_field(i2c, Self::SHUTDOWN_MASK, Self::SHUTDOWN_POSITION, LOW_VALUE).await
  }
}

impl Register for SpO2ConfigurationRegister {
  const ADDRESS: u8 = 0x0A;
}

impl SpO2ConfigurationRegister {
  const ADC_RANGE_POS: u8 = 5;
  const SAMPLE_RATE_POS: u8 = 2;
}

impl ReadWriteRegister for SpO2ConfigurationRegister {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    let value = (config.adc_range as u8) << Self::ADC_RANGE_POS
      | (config.sample_rate as u8) << Self::SAMPLE_RATE_POS
      | config.pulse_width as u8;
    Self::write(i2c, value).await
  }
}

impl MultiLEDModeControlRegister {
  const SLOT2_POS: u8 = 4;
  const SLOT1_POS: u8 = 0;
}

impl Register for MultiLEDModeControlRegister {
  const ADDRESS: u8 = 0x11;
}

impl ReadWriteRegister for MultiLEDModeControlRegister {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    if config.mode == Mode::Multi || config.mode == Mode::ParticleSensingTwo {
      Self::write(
        i2c,
        ((SlotLedMode::Red as u8) << Self::SLOT1_POS)
          | ((SlotLedMode::IR as u8) << Self::SLOT2_POS),
      )
      .await
    } else if config.mode == Mode::ParticleSensingOne {
      Self::write(i2c, (SlotLedMode::Red as u8) << Self::SLOT1_POS).await
    } else {
      Ok(())
    }
  }
}

impl MultiLEDModeControlRegister {
  /// Configures the operating mode and LED slots for the requested assignments.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the register write fails.
  pub(crate) async fn set_channels<I2C: I2c>(
    i2c: &mut I2C,
    channels: [SlotLedMode; 4],
  ) -> Result<(), I2C::Error> {
    let slots_1_2 =
      ((channels[0] as u8) << Self::SLOT1_POS) | ((channels[1] as u8) << Self::SLOT2_POS);
    Self::write(i2c, slots_1_2).await?;
    Ok(())
  }
}

impl MultiLEDModeControl2Register {
  const SLOT3_POS: u8 = 0;
  const SLOT4_POS: u8 = 4;
}

impl Register for MultiLEDModeControl2Register {
  const ADDRESS: u8 = 0x12;
}

impl ReadWriteRegister for MultiLEDModeControl2Register {
  async fn configure<I2C: I2c, const N: usize>(
    i2c: &mut I2C,
    config: &Configuration<N>,
  ) -> Result<(), I2C::Error> {
    if config.mode == Mode::Multi {
      Self::write(i2c, (SlotLedMode::Green as u8) << Self::SLOT3_POS).await
    } else {
      Ok(())
    }
  }
}

impl MultiLEDModeControl2Register {
  /// Configures the operating mode and LED slots for the requested assignments.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the register write fails.
  pub(crate) async fn set_channels<I2C: I2c>(
    i2c: &mut I2C,
    channels: [SlotLedMode; 4],
  ) -> Result<(), I2C::Error> {
    let slots_3_4 =
      ((channels[2] as u8) << Self::SLOT3_POS) | ((channels[3] as u8) << Self::SLOT4_POS);
    Self::write(i2c, slots_3_4).await?;
    Ok(())
  }
}

impl Register for RevisionIDRegister {
  const ADDRESS: u8 = 0xFE;
}

impl ReadableRegister for RevisionIDRegister {}

impl RevisionIDRegister {
  /// Reads the sensor revision ID.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the revision ID register read fails.
  pub(crate) async fn read_revision_id<I2C: I2c>(i2c: &mut I2C) -> Result<u8, I2C::Error> {
    Self::read(i2c).await
  }
}

impl Register for PartIDRegister {
  const ADDRESS: u8 = 0xFF;
}

impl ReadableRegister for PartIDRegister {}

impl PartIDRegister {
  /// Reads the sensor part ID.
  ///
  /// # Errors
  ///
  /// Returns an I2C error if the part ID register read fails.
  pub(crate) async fn read_part_id<I2C: I2c>(i2c: &mut I2C) -> Result<u8, I2C::Error> {
    Self::read(i2c).await
  }
}

/// Sensor operating mode.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
  /// Red-only particle-sensing mode.
  ParticleSensingOne = 0x02,

  /// Red and infrared particle-sensing mode.
  ParticleSensingTwo = 0x03,

  /// Multi-LED mode.
  Multi = 0x07,
}

/// ADC input full-scale range.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdcRange {
  /// 2048 full-scale range.
  Range2048 = 0x00,

  /// 4096 full-scale range.
  Range4096 = 0x01,

  /// 8192 full-scale range.
  Range8192 = 0x02,

  /// 16384 full-scale range.
  Range16384 = 0x03,
}

/// ADC sample rate.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleRate {
  /// 50 samples per second.
  SamplesPerSecond50 = 0x00,

  /// 100 samples per second.
  SamplesPerSecond100 = 0x01,

  /// 200 samples per second.
  SamplesPerSecond200 = 0x02,

  /// 400 samples per second.
  SamplesPerSecond400 = 0x03,

  /// 800 samples per second.
  SamplesPerSecond800 = 0x04,

  /// 1000 samples per second.
  SamplesPerSecond1000 = 0x05,

  /// 1600 samples per second.
  SamplesPerSecond1600 = 0x06,

  /// 3200 samples per second.
  SamplesPerSecond3200 = 0x07,
}

/// LED pulse width.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PulseWidth {
  /// 69 microsecond pulse.
  Microseconds69 = 0x00,

  /// 118 microsecond pulse.
  Microseconds118 = 0x01,

  /// 215 microsecond pulse.
  Microseconds215 = 0x02,

  /// 411 microsecond pulse.
  Microseconds411 = 0x03,
}

/// LED or disabled source assigned to a multi-LED slot.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotLedMode {
  /// No LED assigned to the slot.
  None = 0x00,

  /// Red LED in normal mode.
  Red = 0x01,

  /// Infrared LED in normal mode.
  IR = 0x02,

  /// Green LED in normal mode.
  Green = 0x03,

  /// Red LED in proximity mode.
  ProximityRed = 0x05,

  /// Infrared LED in proximity mode.
  ProximityIR = 0x06,

  /// Green LED in proximity mode.
  ProximityGreen = 0x07,
}
