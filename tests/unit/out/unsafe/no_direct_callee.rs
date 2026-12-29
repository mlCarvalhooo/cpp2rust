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
pub unsafe fn test1_0() -> Result<bool, Exc> {
    return Ok(false);
}
pub unsafe fn test_1(mut fn_: Option<unsafe fn() -> Result<bool, Exc>>) -> Result<i32, Exc> {
    if !((fn_).unwrap()()?) {
        return Ok(1);
    }
    return Ok(0);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((test_1(Some(test1_0 as unsafe fn() -> Result<bool, Exc>),)?) == (1)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
