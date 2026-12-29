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
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct((v), ()));
    CxxVector::push_back((&mut v), (10));
    {
        (v).front().with_mut(|__v| *__v = *__v + 5)
    };
    assert!((((v).front().read()) == 15));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
