#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn function_0(mut y: i32, mut z: i32) -> Result<i32, Exc> {
    let mut x: i32 = 5;
    return Ok(((x + y) + z));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let mut y: i32 = ({ function_0(10, 1)? });
    assert!((y == 16));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
