#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let negate: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {},
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(-x);
        },
        |mut x: f64| -> Result<f64, Exc> {
            return Ok(-x);
        }
    )));
    let mut fi: FnPtr<fn(i32) -> Result<i32, Exc>> =
        (*negate.borrow())
            .clone()
            .spec::<fn(i32) -> Result<i32, Exc>>(0);
    let mut fd: FnPtr<fn(f64) -> Result<f64, Exc>> =
        (*negate.borrow())
            .clone()
            .spec::<fn(f64) -> Result<f64, Exc>>(1);
    assert!((({ fi.call(3,)? }) == -3_i32));
    assert!((({ fd.call(1.5_f64,)? }) == -1.5_f64));
    let square: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {},
        |mut x: i32| -> Result<i32, Exc> {
            return Ok((x * x));
        },
        |mut x: f64| -> Result<f64, Exc> {
            return Ok((x * x));
        }
    )));
    let mut si: FnPtr<fn(i32) -> Result<i32, Exc>> =
        (*square.borrow())
            .clone()
            .spec::<fn(i32) -> Result<i32, Exc>>(0);
    let mut sd: FnPtr<fn(f64) -> Result<f64, Exc>> =
        (*square.borrow())
            .clone()
            .spec::<fn(f64) -> Result<f64, Exc>>(1);
    assert!((({ si.call(3,)? }) == 9));
    assert!((({ sd.call(1.5_f64,)? }) == 2.25_f64));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
