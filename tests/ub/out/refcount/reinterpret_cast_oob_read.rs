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
    let val: Value<u32> = Rc::new(RefCell::new(67305985_u32));
    let mut bytes: Ptr<u8> = (val.as_pointer()).reinterpret_cast::<u8>();
    let mut x: u8 = (elem!(bytes, 4).read());
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
