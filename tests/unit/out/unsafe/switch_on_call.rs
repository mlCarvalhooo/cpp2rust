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
pub unsafe fn double_it_0(mut v: i32) -> Result<i32, Exc> {
    return Ok(((v) * (2)));
}
pub unsafe fn switch_on_call_1(mut x: i32) -> Result<i32, Exc> {
    'switch: {
        match { double_it_0(x)? } {
            __v if __v == 0 => {
                return Ok(100);
            }
            __v if __v == 2 => {
                return Ok(200);
            }
            __v if __v == 4 => {
                return Ok(400);
            }
            _ => {
                return Ok(-1_i32);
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
    assert!(((switch_on_call_1(0,)?) == (100)));
    assert!(((switch_on_call_1(1,)?) == (200)));
    assert!(((switch_on_call_1(2,)?) == (400)));
    assert!(((switch_on_call_1(99,)?) == (-1_i32)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
