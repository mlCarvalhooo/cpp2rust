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
pub unsafe fn function_0(mut y: i32, mut z: i32) -> Result<i32, Exc> {
    let mut x: i32 = 5;
    return Ok((((x) + (y)) + (z)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut y: i32 = function_0(10, 1)?;
    assert!(((y) == (16)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
