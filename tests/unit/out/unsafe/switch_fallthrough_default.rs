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
pub unsafe fn fallthrough_default_0(mut x: i32, mut flag: i32) -> Result<i32, Exc> {
    let mut r: i32 = 0;
    switch!(match x {
        __v if __v == 7 => {
            if (flag != 0) {
                r = 100;
                break;
            };
        }
        _ => {
            r = 42;
            break;
        }
    });
    return Ok(r);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((fallthrough_default_0(7, 0,)?) == (42)));
    assert!(((fallthrough_default_0(7, 1,)?) == (100)));
    assert!(((fallthrough_default_0(99, 0,)?) == (42)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
