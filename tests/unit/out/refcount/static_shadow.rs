#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static value_0: Value<i32> = Rc::new(RefCell::new(5));
);
pub fn param_shadow_1(mut value: i32) -> Result<i32, Exc> {
    return Ok((value + 1));
}
pub fn local_shadow_2() -> Result<i32, Exc> {
    let mut value: i32 = 99;
    return Ok(value);
}
pub fn read_global_3() -> Result<i32, Exc> {
    return Ok(value_0.with(|rc| *rc.borrow()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ param_shadow_1(10,)? }) == 11));
    assert!((({ local_shadow_2()? }) == 99));
    assert!((({ read_global_3()? }) == 5));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {
    let _ = value_0.with(|_| ());
}
