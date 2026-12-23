//! Sensor configuration for the MAX30105.
//!
//! A [`Configuration`] collects the register settings applied by
//! [`MAX30105::configure`](crate::MAX30105::configure).

use crate::register::{
  fifo::SampleAveraging,
  interrupt::Interrupt,
  mode::{AdcRange, Mode, PulseWidth, SampleRate},
};

/// Configuration used to initialize or update the MAX30105 sensor with the specified settings.
///
/// `N_INT` is the number of interrupt sources in [`interrupts`](Configuration::interrupts).
pub struct Configuration<const N_INT: usize> {
  /// Hardware interrupts to enable at the sensor.
  pub interrupts: [Interrupt; N_INT],

  /// Number of samples averaged per FIFO sample.
  pub sample_averaging: SampleAveraging,

  /// Whether the FIFO address counter rolls over to the start of the FIFO when it reaches the end or it will stop
  /// until the data is read or the read/write pointer is changed.
  pub rollover_enabled: bool,

  /// Sensor operating mode.
  ///
  /// The selected mode determines how the FIFO LED slots are populated:
  ///
  /// * [`ParticleSensingOne`](Mode::ParticleSensingOne) uses LED 1 (red) in slot 1.
  /// * [`ParticleSensingTwo`](Mode::ParticleSensingTwo) uses LED 1 (red) in slot 1 and LED 2 (IR) in slot 2.
  /// * [`Multi`](Mode::Multi) uses LED 1 (red), LED 2 (IR), and LED 3 (green)
  ///   in slots 1--3, respectively.
  ///
  /// Slots that are not used by the selected mode are disabled. [`pulse_amplitude`](Configuration::pulse_amplitude)
  /// is applied to every enabled LED slot; it is not a per-slot amplitude setting.
  /// Consult the datasheet for the exact register mapping and time-slot behavior,
  /// as multi-LED mode can differ from these particle-sensing configurations.
  pub mode: Mode,

  /// ADC input current range.
  pub adc_range: AdcRange,

  /// ADC sample rate.
  pub sample_rate: SampleRate,

  /// LED pulse width.
  pub pulse_width: PulseWidth,

  /// LED pulse amplitude.
  pub pulse_amplitude: u8,
}

impl Configuration<0> {
  /// Creates a default configuration with no interrupts enabled.
  ///
  /// The defaults disable FIFO averaging and rollover, select single-LED
  /// particle sensing (LED 1/red), use the 2048 ADC range, 50 samples per
  /// second, a 69 microsecond pulse width, and a `0x24` pulse amplitude for
  /// the enabled LED.
  pub const fn default() -> Self {
    Self {
      interrupts: [Interrupt::None; 0],
      sample_averaging: SampleAveraging::None,
      rollover_enabled: false,
      mode: Mode::ParticleSensingOne,
      adc_range: AdcRange::Range2048,
      sample_rate: SampleRate::SamplesPerSecond50,
      pulse_width: PulseWidth::Microseconds69,
      pulse_amplitude: 0x24,
    }
  }
}
