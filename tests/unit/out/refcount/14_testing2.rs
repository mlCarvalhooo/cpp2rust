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
    let v: Value<i32> = Rc::new(RefCell::new(1));
    let mut ptr: Ptr<i32> = (v.as_pointer());
    assert!(((ptr.read()) == 1));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
