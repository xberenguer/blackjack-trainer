//! Run with `rustc --edition=2024 --test power_registers.rs -o /tmp/stardust-power-test && /tmp/stardust-power-test`.
//! Uses the actual driver with a register-file I2C stand-in; no device access.
extern crate self as esp_hal;
pub struct Blocking;
pub mod delay {
    pub struct Delay;
    impl Delay {
        pub fn new() -> Self {
            Self
        }
        pub fn delay_millis(&self, _: u32) {}
    }
}
pub mod i2c {
    pub mod master {
        use std::{cell::RefCell, marker::PhantomData, rc::Rc};
        pub struct Registers {
            pub bytes: [u8; 256],
            pub fail: bool,
            pub pending_pm1_nacks: u8,
            pub ignored_button_writes: u8,
        }
        impl Registers {
            pub fn new(fill: u8) -> Self {
                let mut bytes = [fill; 256];
                bytes[..2].copy_from_slice(&[0x50, 0x20]);
                Self {
                    bytes,
                    fail: false,
                    pending_pm1_nacks: 0,
                    ignored_button_writes: 0,
                }
            }
        }
        pub struct I2c<'a, T> {
            pub state: Rc<RefCell<Registers>>,
            pub marker: PhantomData<&'a T>,
        }
        impl<T> I2c<'_, T> {
            pub fn write_read(
                &mut self,
                address: u8,
                data: &[u8],
                out: &mut [u8],
            ) -> Result<(), ()> {
                let mut state = self.state.borrow_mut();
                if state.fail {
                    return Err(());
                }
                if address == 0x6e && state.pending_pm1_nacks > 0 {
                    state.pending_pm1_nacks -= 1;
                    return Err(());
                }
                let start = usize::from(data[0]);
                out.copy_from_slice(&state.bytes[start..start + out.len()]);
                Ok(())
            }
            pub fn write(&mut self, address: u8, data: &[u8]) -> Result<(), ()> {
                let mut state = self.state.borrow_mut();
                if state.fail {
                    return Err(());
                }
                if address == 0x6e {
                    if data[0] == 0x49 && state.ignored_button_writes > 0 {
                        state.ignored_button_writes -= 1;
                        return Ok(());
                    }
                    state.bytes[usize::from(data[0])] = data[1];
                }
                Ok(())
            }
        }
    }
}
#[path = "../src/power.rs"]
mod power;
#[test]
fn amplifier_configures_gpio3_and_verifies_both_levels() {
    use i2c::master::{I2c, Registers};
    use std::{cell::RefCell, marker::PhantomData, rc::Rc};
    let state = Rc::new(RefCell::new(Registers::new(0xff)));
    let mut p = power::Power::new(I2c {
        state: state.clone(),
        marker: PhantomData,
    });
    assert!(p.pmic && p.codec && p.led_off && p.amp_output && !p.amp_on);
    {
        let bytes = &state.borrow().bytes;
        assert_eq!(
            bytes[0x10], 0xff,
            "GPIO3 becomes output; unrelated GPIO modes preserved"
        );
        assert_eq!(
            bytes[0x13], 0xf3,
            "GPIO2/3 push-pull; unrelated drive bits preserved"
        );
        assert_eq!(bytes[0x16], 0x0f, "GPIO2/3 two-bit mux fields cleared only");
        assert_eq!(bytes[0x11] & 8, 0, "amp inactive after boot");
    }
    p.amplifier(true);
    assert!(p.amp_on && p.amp_output);
    assert_eq!(state.borrow().bytes[0x11] & 8, 8);
    p.amplifier(false);
    assert!(!p.amp_on && p.amp_output);
    state.borrow_mut().fail = true;
    p.verify_amplifier();
    assert!(
        !p.amp_on && !p.amp_output,
        "failed readback must never claim enabled"
    );
    p.amplifier(true);
    assert!(!p.amp_on, "failed configuration must not claim enabled");
    state.borrow_mut().fail = false;
    p.amplifier(true);
    assert!(
        p.amp_on && p.amp_output,
        "successful retry enables amplifier"
    );
}
#[test]
fn amplifier_defaults_from_input_to_push_pull_output() {
    use i2c::master::{I2c, Registers};
    use std::{cell::RefCell, marker::PhantomData, rc::Rc};
    let state = Rc::new(RefCell::new(Registers::new(0)));
    let mut p = power::Power::new(I2c {
        state: state.clone(),
        marker: PhantomData,
    });
    assert!(p.amp_output && !p.amp_on);
    assert_eq!(
        state.borrow().bytes[0x10],
        0x0c,
        "both rail GPIO2 and amp GPIO3 are outputs"
    );
    p.amplifier(true);
    assert_eq!(state.borrow().bytes[0x11] & 0x0c, 0x0c);
    assert!(p.amp_on);
}

#[test]
fn startup_recovers_wake_nack_and_checks_power_key_write() {
    use i2c::master::{I2c, Registers};
    use std::{cell::RefCell, marker::PhantomData, rc::Rc};
    let mut registers = Registers::new(0);
    registers.bytes[0x09] = 0xaf;
    registers.bytes[0x49] = 0x6f;
    registers.bytes[0x4a] = 1;
    registers.pending_pm1_nacks = 1;
    registers.ignored_button_writes = 1;
    let state = Rc::new(RefCell::new(registers));
    let power = power::Power::new(I2c {
        state: state.clone(),
        marker: PhantomData,
    });
    assert!(power.pmic);
    assert_eq!(power.power_button_before, Some(0x6f));
    assert_eq!(power.power_button_config, Some(0x6e));
    let registers = state.borrow();
    assert_eq!(registers.bytes[0x09], 0xa0, "keep unrelated I2C bits");
    assert_eq!(registers.bytes[0x49], 0x6e, "change single-tap bit only");
    assert_eq!(
        registers.bytes[0x4a], 1,
        "keep double-click shutdown policy"
    );
}

#[test]
fn unconfirmed_power_key_is_retried_during_operation() {
    use i2c::master::{I2c, Registers};
    use std::{cell::RefCell, marker::PhantomData, rc::Rc};
    let mut registers = Registers::new(0);
    registers.bytes[0x49] = 0x31;
    registers.ignored_button_writes = u8::MAX;
    let state = Rc::new(RefCell::new(registers));
    let mut power = power::Power::new(I2c {
        state: state.clone(),
        marker: PhantomData,
    });
    assert!(power.pmic && power.amp_output);
    assert_eq!(power.power_button_before, Some(0x31));
    assert_eq!(
        power.power_button_config, None,
        "an ACK alone proves nothing"
    );
    state.borrow_mut().ignored_button_writes = 0;
    power.refresh();
    assert_eq!(power.power_button_config, Some(0x30));
    assert_eq!(state.borrow().bytes[0x49], 0x30);
}
