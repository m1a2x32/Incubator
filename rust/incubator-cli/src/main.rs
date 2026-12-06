#![forbid(unsafe_code)]

use linux_embedded_hal::I2cdev;
use sequent_hat::{Hat, MAX_DUTY};
use std::{env, process::ExitCode};

const USAGE: &str = "Usage: incubator-cli <device> <stack> <command>
Commands:
  info
  relay get <1-8>
  relay set <1-8> <on|off>
  pwm get <1-4>
  pwm set <1-4> <duty in hundredths of a percent, 0-10000>";

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Info,
    RelayGet(u8),
    RelaySet(u8, bool),
    PwmGet(u8),
    PwmSet(u8, u16),
}

#[derive(Debug, PartialEq, Eq)]
struct Args<'a> {
    device: &'a str,
    stack: u8,
    command: Command,
}

fn channel(value: &str, max: u8) -> Result<u8, String> {
    let n = value.parse::<u8>().map_err(|_| "invalid channel")?;
    if !(1..=max).contains(&n) {
        return Err(format!("channel must be 1..={max}"));
    }
    Ok(n)
}

fn parse<'a>(args: &[&'a str]) -> Result<Args<'a>, String> {
    let [device, stack, command @ ..] = args else {
        return Err("missing device or stack".into());
    };
    let stack = stack.parse::<u8>().map_err(|_| "invalid stack ID")?;
    if stack > 7 {
        return Err("stack must be 0..=7".into());
    }
    let command = match command {
        ["info"] => Command::Info,
        ["relay", "get", ch] => Command::RelayGet(channel(ch, 8)?),
        ["relay", "set", ch, state] => {
            let on = match *state {
                "on" => true,
                "off" => false,
                _ => return Err("relay state must be on or off".into()),
            };
            Command::RelaySet(channel(ch, 8)?, on)
        }
        ["pwm", "get", ch] => Command::PwmGet(channel(ch, 4)?),
        ["pwm", "set", ch, duty] => {
            let duty = duty.parse::<u16>().map_err(|_| "invalid duty")?;
            if duty > MAX_DUTY {
                return Err("duty must be 0..=10000".into());
            }
            Command::PwmSet(channel(ch, 4)?, duty)
        }
        _ => return Err("unknown command or wrong argument count".into()),
    };
    Ok(Args {
        device,
        stack,
        command,
    })
}

fn run(args: Args<'_>) -> Result<(), String> {
    let bus = I2cdev::new(args.device).map_err(|e| format!("open I2C bus: {e}"))?;
    let mut hat = Hat::new(bus, args.stack).map_err(|e| format!("{e:?}"))?;

    // A successful info read is not proof of board identity. Verify the address
    // and board model on the bench before issuing actuator commands.
    match args.command {
        Command::Info => {
            let rev = hat.revision().map_err(|e| format!("{e:?}"))?;
            println!("Hardware: {}.{}", rev.hardware.0, rev.hardware.1);
            println!("Firmware: {}.{}", rev.firmware.0, rev.firmware.1);
        }
        Command::RelayGet(ch) => {
            println!("{}", hat.relay(ch).map_err(|e| format!("{e:?}"))?);
        }
        Command::RelaySet(ch, on) => {
            hat.set_relay(ch, on).map_err(|e| format!("{e:?}"))?;
        }
        Command::PwmGet(ch) => {
            let duty = hat.pwm(ch).map_err(|e| format!("{e:?}"))?;
            println!("{duty}");
        }
        Command::PwmSet(ch, duty) => {
            hat.set_pwm(ch, duty).map_err(|e| format!("{e:?}"))?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    if refs == ["--help"] || refs == ["-h"] {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match parse(&refs).and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_commands() {
        assert_eq!(
            parse(&["/dev/i2c-1", "0", "info"]).unwrap().command,
            Command::Info
        );
        assert_eq!(
            parse(&["/dev/i2c-1", "7", "relay", "set", "8", "off"])
                .unwrap()
                .command,
            Command::RelaySet(8, false)
        );
        assert_eq!(
            parse(&["/dev/i2c-1", "0", "pwm", "set", "4", "10000"])
                .unwrap()
                .command,
            Command::PwmSet(4, 10000)
        );
    }

    #[test]
    fn rejects_invalid_commands() {
        for args in [
            &["/dev/i2c-1", "8", "info"][..],
            &["/dev/i2c-1", "0", "relay", "get", "0"],
            &["/dev/i2c-1", "0", "relay", "set", "1", "yes"],
            &["/dev/i2c-1", "0", "pwm", "set", "5", "0"],
            &["/dev/i2c-1", "0", "pwm", "set", "1", "10001"],
            &["/dev/i2c-1", "0", "info", "extra"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }
}
