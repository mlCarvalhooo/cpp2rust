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
pub unsafe fn while_in_switch_break_0(mut n: i32) -> Result<i32, Exc> {
    let mut r: i32 = 0;
    'switch: {
        match { n } {
            __v if __v == 0 => {
                let mut i: i32 = 0;
                'loop_: while ((i) < (10)) {
                    if ((i) == (4)) {
                        break 'loop_;
                    }
                    r += i;
                    i.prefix_inc();
                }
                r += 1000;
                break 'switch;
            }
            _ => {
                r = -1_i32;
                break 'switch;
            }
        }
    };
    return Ok(r);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((while_in_switch_break_0(0,)?) == (1006)));
    assert!(((while_in_switch_break_0(99,)?) == (-1_i32)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
