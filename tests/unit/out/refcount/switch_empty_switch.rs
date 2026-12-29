#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn empty_switch_0(mut x: i32) -> Result<i32, Exc> {
    'switch: {
        match { x } {
            _ => {}
        }
    };
    return Ok(x);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ empty_switch_0(5,)? }) == 5));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
