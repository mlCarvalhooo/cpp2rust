#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type anon_0 = u32;
pub const anon_0_ALPHA: anon_0 = 7;
pub fn a_value_1() -> Result<i32, Exc> {
    let mut x: i32 = 0;
    x |= (anon_0_ALPHA as i32);
    return Ok(x);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ a_value_1()? }) == 7));
    assert!((({ b_value_2()? }) == 9));
    return Ok(0);
}
pub type anon_3 = u32;
pub const anon_3_BETA: anon_3 = 9;
pub fn b_value_2() -> Result<i32, Exc> {
    let mut x: i32 = 0;
    x |= (anon_3_BETA as i32);
    return Ok(x);
}
pub fn __cpp2rust_init_globals() {}
