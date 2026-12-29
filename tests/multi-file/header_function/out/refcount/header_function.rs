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
    assert!((({ helper_0(42,)? }) == 43));
    return Ok(0);
}
pub fn unrelated1_1() -> Result<i32, Exc> {
    return Ok(1);
}
pub fn unrelated2_2() -> Result<i32, Exc> {
    return Ok(2);
}
pub fn unrelated3_3() -> Result<i32, Exc> {
    return Ok(3);
}
pub fn helper_0(mut x: i32) -> Result<i32, Exc> {
    _ = &({ unrelated1_1()? });
    _ = &({ unrelated2_2()? });
    _ = &({ unrelated3_3()? });
    return Ok((x + 1));
}
pub fn __cpp2rust_init_globals() {}
