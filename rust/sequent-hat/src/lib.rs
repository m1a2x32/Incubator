#![no_std]
#![forbid(unsafe_code)]

//! SM-H-001 register driver. Requires exclusive logical ownership of the HAT:
//! register-pointer reads and relay read-modify-write must not interleave
//! with another process or driver targeting the same board.

use embedded_hal::i2c::I2c;

mod reg {
    pub const RELAYS: u8 = 0x00;
    pub const PWM: u8 = 0x30;
    pub const REVISION: u8 = 0x78;
}

const MAX_READS: usize = 10;
pub const MAX_DUTY: u16 = 10_000;

#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Bus(E),
    InvalidStack,
    InvalidChannel,
    InvalidDuty,
    UnstableRead,
    ReadbackMismatch,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Revision {
    pub hardware: (u8, u8),
    pub firmware: (u8, u8),
}

pub struct Hat<B> {
    bus: B,
    address: u8,
}

impl<B: I2c> Hat<B> {
    /// Stack ID is the DIP-switch value, 0 through 7. Does not write outputs.
    pub fn new(bus: B, stack: u8) -> Result<Self, Error<B::Error>> {
        if stack > 7 {
            return Err(Error::InvalidStack);
        }
        Ok(Self {
            bus,
            address: 0x28 + stack,
        })
    }

    pub fn release(self) -> B {
        self.bus
    }

    fn read<const N: usize>(&mut self, register: u8) -> Result<[u8; N], Error<B::Error>> {
        let mut data = [0; N];
        // Match the documented vendor transport: STOP between pointer and read.
        self.bus
            .write(self.address, &[register])
            .map_err(Error::Bus)?;
        self.bus.read(self.address, &mut data).map_err(Error::Bus)?;
        Ok(data)
    }

    fn write(&mut self, frame: &[u8]) -> Result<(), Error<B::Error>> {
        self.bus.write(self.address, frame).map_err(Error::Bus)
    }

    fn stable<const N: usize>(
        &mut self,
        register: u8,
        mask: [u8; N],
    ) -> Result<[u8; N], Error<B::Error>> {
        let mut previous = self.read::<N>(register)?;
        for _ in 1..MAX_READS {
            let current = self.read::<N>(register)?;
            if (0..N).all(|i| (current[i] & mask[i]) == (previous[i] & mask[i])) {
                return Ok(current);
            }
            previous = current;
        }
        Err(Error::UnstableRead)
    }

    pub fn revision(&mut self) -> Result<Revision, Error<B::Error>> {
        let [hm, hn, fm, fn_] = self.read(reg::REVISION)?;
        Ok(Revision {
            hardware: (hm, hn),
            firmware: (fm, fn_),
        })
    }

    pub fn relay_mask(&mut self) -> Result<u8, Error<B::Error>> {
        Ok(self.stable(reg::RELAYS, [0xff])?[0])
    }

    fn channel_index(channel: u8, max: u8) -> Result<u8, Error<B::Error>> {
        if (1..=max).contains(&channel) {
            Ok(channel - 1)
        } else {
            Err(Error::InvalidChannel)
        }
    }

    pub fn relay(&mut self, channel: u8) -> Result<bool, Error<B::Error>> {
        let bit = 1 << Self::channel_index(channel, 8)?;
        Ok(self.relay_mask()? & bit != 0)
    }

    /// Preserves other relay bits. Requires exclusive access to the board.
    /// Readback reflects the MCU register, not physical contact position.
    pub fn set_relay(&mut self, channel: u8, on: bool) -> Result<(), Error<B::Error>> {
        let bit = 1 << Self::channel_index(channel, 8)?;
        let before = self.relay_mask()?;
        let expected = if on { before | bit } else { before & !bit };
        self.write(&[reg::RELAYS, expected])?;
        if self.relay_mask()? != expected {
            return Err(Error::ReadbackMismatch);
        }
        Ok(())
    }

    /// Duty in hundredths of a percent (0..=10000).
    pub fn pwm(&mut self, channel: u8) -> Result<u16, Error<B::Error>> {
        let register = reg::PWM + 2 * Self::channel_index(channel, 4)?;
        // Vendor ignores the lowest two bits when checking read stability.
        let duty = u16::from_le_bytes(self.stable(register, [0xfc, 0xff])?);
        if duty > MAX_DUTY {
            return Err(Error::InvalidDuty);
        }
        Ok(duty)
    }

    /// Open-drain PWM shares hardware with the matching DAC output.
    /// The caller must ensure both outputs are safe before changing duty.
    pub fn set_pwm(&mut self, channel: u8, duty: u16) -> Result<(), Error<B::Error>> {
        let register = reg::PWM + 2 * Self::channel_index(channel, 4)?;
        if duty > MAX_DUTY {
            return Err(Error::InvalidDuty);
        }
        let [lo, hi] = duty.to_le_bytes();
        self.write(&[register, lo, hi])
    }
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests;
