# Incubator Rust controller — first milestone

A minimal, synchronous userspace driver for the Sequent Microsystems
SM-H-001 Home Automation HAT and a Linux commissioning CLI. Existing STM32
code is intentionally untouched.

## Structure

- `sequent-hat`: allocation-free, no_std, generic over embedded-hal 1.0 I2c.
- `incubator-cli`: Linux adapter and explicit diagnostic commands.

No vendor library or kernel module is required beyond Linux's standard I2C
support. The vendor repository is a protocol reference:
https://github.com/SequentMicrosystems/ioplus-rpi

## Build and test

From this directory:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
```

## Commission on Pi

Enable I2C, verify the modified connector pinout and supply, and confirm the
device address with i2cdetect. The examples assume stack 0 at 0x28.
Use a user with permission to access /dev/i2c-1.

```sh
./target/release/incubator-cli /dev/i2c-1 0 info
./target/release/incubator-cli /dev/i2c-1 0 relay get 1
./target/release/incubator-cli /dev/i2c-1 0 pwm get 1
```

Only with external loads disconnected, and after confirming the board identity:

```sh
./target/release/incubator-cli /dev/i2c-1 0 relay set 1 on
./target/release/incubator-cli /dev/i2c-1 0 relay set 1 off
./target/release/incubator-cli /dev/i2c-1 0 pwm set 1 10000
./target/release/incubator-cli /dev/i2c-1 0 pwm set 1 0
```

PWM is expressed as integer hundredths of a percent. PWM and the corresponding
DAC channel share hardware: do not connect conflicting loads. A successful
write does not prove physical actuator motion. Outputs may remain energized
after this one-shot CLI exits or communication fails; this is not an automatic
controller or safety system. Use one process to own the board; do not run
ioplus or other register clients concurrently. The register pointer and
relay read-modify-write require exclusive logical ownership.

## Scope and verification

Mocked tests cover byte-level transactions, addressing, endian conversion,
relay preservation, consistency checks, argument validation and error paths.
Hardware commissioning, watchdog configuration, ADC/DAC and RS485/Modbus
drivers are deferred. Confirm register behavior against the actual HAT
firmware before connecting actuators.
