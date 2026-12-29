#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn identity_0(mut x: i32) -> Result<i32, Exc> {
    return Ok(x);
}
pub fn apply_1(mut x: i32, mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>>) -> Result<i32, Exc> {
    if !(fn_).is_null() {
        return Ok(({ fn_.call(x)? }));
    }
    return Ok(x);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ apply_1(5, FnPtr::<fn(i32) -> Result<i32, Exc>>::null(),)? }) == 5));
    assert!((({ apply_1(5, FnPtr::<fn(i32) -> Result<i32, Exc>>::null(),)? }) == 5));
    assert!((({ apply_1(5, FnPtr::<fn(i32) -> Result<i32, Exc>>::new(identity_0),)? }) == 5));
    let mut negate: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
            {
                return Ok(-x);
            }
        });
    assert!((({ apply_1(5, (negate).clone(),)? }) == -5_i32));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
