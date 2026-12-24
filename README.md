![GitHub License](https://img.shields.io/github/license/dsst95/max30105)
[![Build and test CI](https://github.com/dsst95/max30105/actions/workflows/rust_ci.yml/badge.svg)](https://github.com/dsst95/max30105/actions/workflows/rust_ci.yml)
[![Build and deploy release](https://github.com/dsst95/max30105/actions/workflows/deploy_release.yml/badge.svg)](https://github.com/dsst95/max30105/actions/workflows/deploy_release.yml)
[![codecov](https://codecov.io/github/dsst95/max30105/graph/badge.svg?token=J8OOTKH6JG)](https://codecov.io/github/dsst95/max30105)
![Crates.io Version](https://img.shields.io/crates/v/max30105)
![Crates.io Total Downloads](https://img.shields.io/crates/d/max3015)
![docs.rs](https://img.shields.io/docsrs/max30105)

# Rust based driver for the MAX30105 sensor

This is an asynchronous, `no_std::no-alloc` Rust driver for the [MAX30105](https://www.analog.com/media/en/technical-documentation/data-sheets/MAX30105.pdf) optical particle sensor,
built on [embedded-hal-async](https://docs.rs/embedded-hal-async/latest/embedded_hal_async/) and therefore the driver is platform independent.

The driver supports sensor configuration, FIFO reads, interrupt status
checks, temperature reads, and LED/amplitude control.

## Usage

Add the crate and an [embedded-hal-async](https://docs.rs/embedded-hal-async/latest/embedded_hal_async/)` implementation for your target:

```toml
[dependencies]
embedded-hal-async = "1"
max30105 = "1.0.7"
```

Create the driver with the application's I2C bus and delay provider, then
apply a configuration:

```rust
use embedded_hal_async::{delay::DelayNs, i2c::I2c};
use max30105::{Configuration, MAX30105};

# async fn example<I2C, Delay>(i2c: I2C, delay: Delay)
# where
#     I2C: I2c,
#     Delay: DelayNs,
# {
let mut sensor = MAX30105::new(i2c, delay);
sensor
    .configure(&Configuration::default())
    .await
    .expect("sensor configuration failed");
# }
```

`Configuration::default()` enables single-LED particle sensing (LED 1/red)
with FIFO averaging and rollover disabled. Its acquisition settings are the
2048 ADC range, 50 samples per second, a 69 microsecond pulse width, and pulse
amplitude `0x24`.

For more configuration options with FIFO and interrupt examples, see the crate-level documentation.

## Documentation

- API documentation: <https://docs.rs/max30105>
- Source: <https://github.com/dsst95/max30105>

This is embedded-device software. Application I2C and interrupt-pin types
will depend on your board support crate.

# Minimum Supported Rust Version (MSRV)

This crate is guaranteed to compile on stable Rust 1.100 and up. It might compile with older versions but that may change in any new patch release.

## License

This project is licensed under the
[GNU General Public License v3.0 or later](LICENSE).

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md)
before opening an issue or pull request.
