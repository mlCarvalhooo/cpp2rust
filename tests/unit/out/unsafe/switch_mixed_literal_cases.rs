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
pub unsafe fn mixed_literal_cases_0(mut x: i32) -> Result<i32, Exc> {
    'switch: {
        match { x } {
            __v if __v == -1_i32 => {
                return Ok(1);
            }
            __v if __v == 16 => {
                return Ok(2);
            }
            __v if __v == 65152 => {
                return Ok(3);
            }
            __v if __v == -255_i32 => {
                return Ok(4);
            }
            _ => {
                return Ok(0);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((mixed_literal_cases_0(-1_i32,)?) == (1)));
    assert!(((mixed_literal_cases_0(16,)?) == (2)));
    assert!(((mixed_literal_cases_0(65152,)?) == (3)));
    assert!(((mixed_literal_cases_0(-255_i32,)?) == (4)));
    assert!(((mixed_literal_cases_0(7,)?) == (0)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
