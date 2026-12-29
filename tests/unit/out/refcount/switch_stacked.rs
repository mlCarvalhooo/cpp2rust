#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn stacked_0(mut x: i32) -> Result<i32, Exc> {
    let mut r: i32 = 0;
    'switch: {
        match { x } {
            __v if __v == 1 || __v == 2 || __v == 3 => {
                r = 100;
                break 'switch;
            }
            __v if __v == 4 || __v == 5 => {
                r = 200;
                break 'switch;
            }
            _ => {
                r = 300;
                break 'switch;
            }
        }
    };
    return Ok(r);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ stacked_0(1,)? }) == 100));
    assert!((({ stacked_0(3,)? }) == 100));
    assert!((({ stacked_0(5,)? }) == 200));
    assert!((({ stacked_0(9,)? }) == 300));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
