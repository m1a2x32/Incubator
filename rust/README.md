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

## Development container

The repository's default Dev Container is now the Rust environment (Debian
Bookworm, Rust/Cargo, rustfmt, Clippy, rust-analyzer, and i2c-tools).
No host Rust toolchain or C compiler is needed.

With Docker running and VS Code plus the Dev Containers extension installed:

1. Open the repository root in VS Code, not the rust subdirectory.
2. Run **Dev Containers: Reopen in Container** from the command palette.
3. In the integrated terminal, run:

```sh
cd rust
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
```

Alternatively, from the repository root in a POSIX shell (Docker only):

```sh
docker build -t incubator-dev .devcontainer
docker run --rm -it --mount "type=bind,src=$PWD,dst=/workspace" \
  -w /workspace/rust incubator-dev bash
```

The container runs as a non-root development user. On Linux, the plain Docker
command may need bind-mount ownership adjustments if your host UID differs
from the image user's UID. VS Code Dev Containers handles UID mapping on
supported Linux hosts.

Mock tests require no HAT or I2C device. I2C access on the actual Pi requires the
host's I2C interface and permissions; no host USB/I2C devices are mounted by
default. The prior STM32 container configuration remains in Git history.

## Build and test

From this directory:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
```

## Cross-compile for Raspberry Pi Zero 2 W

Rebuild the Dev Container after changing its Dockerfile. All cross-linkers,
target standard libraries and target libc development files are included.
From the `rust/` directory inside the container:

```sh
cargo pi     # 64-bit Raspberry Pi OS (primary target)
cargo pi32   # 32-bit Raspberry Pi OS (optional target)
```

The aliases select the target explicitly; ordinary cargo test remains native.
The resulting binaries are under
`target/aarch64-unknown-linux-gnu/release/incubator-cli` and
`target/armv7-unknown-linux-gnueabihf/release/incubator-cli`.

Check the Pi's userspace architecture and libc before choosing a binary:
```sh
dpkg --print-architecture
getconf GNU_LIBC_VERSION
```
Choose arm64 or armhf respectively. The GNU targets are dynamically linked;
the container uses Debian Bookworm (glibc 2.36). Use Raspberry Pi OS Bookworm
or newer with the matching architecture; older systems are not supported
by this build configuration. Transfer the matching binary with SCP, e.g.:
```sh
scp target/aarch64-unknown-linux-gnu/release/incubator-cli user@pi:~/
```
Replace user and pi with your actual SSH login and hostname. On the Pi run
`./incubator-cli /dev/i2c-1 0 info` before any actuator writes. Docker and Rust
are not required on the Pi. Cross-builds verify compilation and linking, not
hardware behavior.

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
