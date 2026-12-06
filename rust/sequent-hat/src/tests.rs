use super::*;
use embedded_hal::i2c::{ErrorKind, ErrorType, Operation};
use std::{collections::VecDeque, vec::Vec};

enum Step {
    Write(Vec<u8>),
    Read(Vec<u8>),
    Fail,
}

struct Mock {
    address: u8,
    steps: VecDeque<Step>,
}

impl Mock {
    fn new(address: u8, steps: Vec<Step>) -> Self {
        Self {
            address,
            steps: steps.into(),
        }
    }

    fn done(self) {
        assert!(self.steps.is_empty(), "unconsumed transactions");
    }
}

impl ErrorType for Mock {
    type Error = ErrorKind;
}

impl I2c for Mock {
    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
        assert_eq!(address, self.address);
        assert_eq!(operations.len(), 1, "expected separate transactions");
        let step = self.steps.pop_front().expect("unexpected transaction");
        match (&mut operations[0], step) {
            (Operation::Write(actual), Step::Write(expected)) => {
                assert_eq!(*actual, expected.as_slice());
            }
            (Operation::Read(actual), Step::Read(expected)) => {
                actual.copy_from_slice(&expected);
            }
            (_, Step::Fail) => return Err(ErrorKind::Other),
            _ => panic!("unexpected operation"),
        }
        Ok(())
    }
}

fn w(data: &[u8]) -> Step {
    Step::Write(data.into())
}

fn r(data: &[u8]) -> Step {
    Step::Read(data.into())
}

#[test]
fn revision_and_stack_address() {
    let mut hat = Hat::new(Mock::new(0x2f, std::vec![w(&[0x78]), r(&[5, 1, 2, 3])]), 7)
        .unwrap();
    assert_eq!(
        hat.revision(),
        Ok(Revision {
            hardware: (5, 1),
            firmware: (2, 3),
        })
    );
    hat.release().done();
}

#[test]
fn invalid_stack() {
    assert!(matches!(
        Hat::new(Mock::new(0x28, std::vec![]), 8),
        Err(Error::InvalidStack)
    ));
}

#[test]
fn relay_preserves_other_bits_and_verifies() {
    let mut hat = Hat::new(
        Mock::new(
            0x28,
            std::vec![
                w(&[0]), r(&[2]), w(&[0]), r(&[2]),
                w(&[0, 0x82]),
                w(&[0]), r(&[0x82]), w(&[0]), r(&[0x82]),
            ],
        ),
        0,
    ).unwrap();
    assert_eq!(hat.set_relay(8, true), Ok(()));
    hat.release().done();
}

#[test]
fn relay_off_and_readback_failure() {
    let mut hat = Hat::new(
        Mock::new(
            0x28,
            std::vec![
                w(&[0]), r(&[3]), w(&[0]), r(&[3]),
                w(&[0, 2]),
                w(&[0]), r(&[3]), w(&[0]), r(&[3]),
            ],
        ),
        0,
    ).unwrap();
    assert_eq!(hat.set_relay(1, false), Err(Error::ReadbackMismatch));
    hat.release().done();
}

#[test]
fn pwm_address_and_little_endian() {
    let mut hat = Hat::new(Mock::new(0x28, std::vec![w(&[0x36, 0x10, 0x27])]), 0)
        .unwrap();
    assert_eq!(hat.set_pwm(4, 10_000), Ok(()));
    hat.release().done();
}

#[test]
fn pwm_read_tolerates_low_bit_jitter() {
    let mut hat = Hat::new(
        Mock::new(0x28, std::vec![w(&[0x32]), r(&[0x88, 0x13]), w(&[0x32]), r(&[0x89, 0x13])]),
        0,
    ).unwrap();
    assert_eq!(hat.pwm(2), Ok(5001));
    hat.release().done();
}

#[test]
fn invalid_arguments_do_not_touch_bus() {
    let mut hat = Hat::new(Mock::new(0x28, std::vec![]), 0).unwrap();
    assert_eq!(hat.set_relay(0, true), Err(Error::InvalidChannel));
    assert_eq!(hat.relay(9), Err(Error::InvalidChannel));
    assert_eq!(hat.set_pwm(5, 0), Err(Error::InvalidChannel));
    assert_eq!(hat.set_pwm(1, 10_001), Err(Error::InvalidDuty));
    hat.release().done();
}

#[test]
fn unstable_reads_are_bounded() {
    let mut steps = Vec::new();
    for i in 0..10 {
        steps.push(w(&[0]));
        steps.push(r(&[i % 2]));
    }
    let mut hat = Hat::new(Mock::new(0x28, steps), 0).unwrap();
    assert_eq!(hat.relay_mask(), Err(Error::UnstableRead));
    hat.release().done();
}

#[test]
fn transport_error_is_propagated() {
    let mut hat = Hat::new(Mock::new(0x28, std::vec![Step::Fail]), 0).unwrap();
    assert_eq!(hat.revision(), Err(Error::Bus(ErrorKind::Other)));
    hat.release().done();
}
