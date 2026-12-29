#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test1_0() -> Result<bool, Exc> {
    return Ok(false);
}
pub fn test_1(mut fn_: FnPtr<fn() -> Result<bool, Exc>>) -> Result<i32, Exc> {
    if !({ fn_.call()? }) {
        return Ok(1);
    }
    return Ok(0);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ test_1(FnPtr::<fn() -> Result<bool, Exc>>::new(test1_0),)? }) == 1));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
