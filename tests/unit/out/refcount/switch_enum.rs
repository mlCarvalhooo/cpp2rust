#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Color = u32;
pub const Color_kRed: Color = 0;
pub const Color_kGreen: Color = 1;
pub const Color_kBlue: Color = 2;
pub fn switch_enum_0(mut c: Color) -> Result<i32, Exc> {
    'switch: {
        match { (c as i32) } {
            __v if __v == (Color_kRed as i32) => {
                return Ok(10);
            }
            __v if __v == (Color_kGreen as i32) => {
                return Ok(20);
            }
            __v if __v == (Color_kBlue as i32) => {
                return Ok(30);
            }
            _ => {}
        }
    };
    return Ok(-1_i32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ switch_enum_0(Color_kRed,)? }) == 10));
    assert!((({ switch_enum_0(Color_kGreen,)? }) == 20));
    assert!((({ switch_enum_0(Color_kBlue,)? }) == 30));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
