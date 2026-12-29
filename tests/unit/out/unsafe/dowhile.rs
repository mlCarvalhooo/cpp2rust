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
pub unsafe fn dowhile_0(mut x: i32) -> Result<i32, Exc> {
    let mut __do_while = true;
    'loop_: while __do_while || ((x) <= (200)) {
        __do_while = false;
        x += 1;
        let mut __do_while = true;
        'loop_: while __do_while || ((x) <= (100)) {
            __do_while = false;
            x += 1;
            x += 1;
        }
        x += 1;
    }
    return Ok(x);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((dowhile_0(0,)?) == (202)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
