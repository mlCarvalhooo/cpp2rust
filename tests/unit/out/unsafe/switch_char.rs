#![deny(unused_must_use)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn switch_char_0(mut c: libc::c_char) -> Result<i32, Exc> {
    'switch: {
        match { (c as i32) } {
            __v if __v == (('a' as libc::c_char) as i32) => {
                return Ok(1);
            }
            __v if __v == (('b' as libc::c_char) as i32) => {
                return Ok(2);
            }
            __v if __v == (('\n' as libc::c_char) as i32) => {
                return Ok(3);
            }
            __v if __v == (('\0' as libc::c_char) as i32) => {
                return Ok(4);
            }
            _ => {
                return Ok(0);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub type Color = u32;
pub const Color_kRed: Color = 0;
pub const Color_kGreen: Color = 1;
pub const Color_kBlue: Color = 2;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((switch_char_0(('a' as libc::c_char),)?) == (1)));
    assert!(((switch_char_0(('b' as libc::c_char),)?) == (2)));
    assert!(((switch_char_0(('\n' as libc::c_char),)?) == (3)));
    assert!(((switch_char_0(('\0' as libc::c_char),)?) == (4)));
    assert!(((switch_char_0(('z' as libc::c_char),)?) == (0)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
