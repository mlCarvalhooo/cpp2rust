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
    let a0: Value<f64> = Rc::new(RefCell::new(3.14_f64));
    let a1: Value<f64> = Rc::new(RefCell::new(2.71_f64));
    _ = (libcc2rs::min(
        (a0.as_pointer()).bind_lvalue_const(),
        (a1.as_pointer()).bind_lvalue_const(),
    ))
    .const_cast();
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
