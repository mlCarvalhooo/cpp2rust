#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn stacked_with_inner_fallthrough_0(mut x: i32, mut flag: i32) -> Result<i32, Exc> {
    let mut r: i32 = 0;
    switch!(match x {
        __v if __v == 1 || __v == 2 || __v == 3 => {
            if !(flag != 0) {
                r = 50;
                break;
            };
        }
        _ => {
            r = 999;
            break;
        }
    });
    return Ok(r);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ stacked_with_inner_fallthrough_0(1, 0,)? }) == 50));
    assert!((({ stacked_with_inner_fallthrough_0(2, 1,)? }) == 999));
    assert!((({ stacked_with_inner_fallthrough_0(99, 0,)? }) == 999));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
