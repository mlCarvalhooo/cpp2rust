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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((helper_0(42,)?) == (43)));
    return Ok(0);
}
pub unsafe fn unrelated1_1() -> Result<i32, Exc> {
    return Ok(1);
}
pub unsafe fn unrelated2_2() -> Result<i32, Exc> {
    return Ok(2);
}
pub unsafe fn unrelated3_3() -> Result<i32, Exc> {
    return Ok(3);
}
pub unsafe fn helper_0(mut x: i32) -> Result<i32, Exc> {
    _ = &(unrelated1_1()?);
    _ = &(unrelated2_2()?);
    _ = &(unrelated3_3()?);
    return Ok(((x) + (1)));
}
pub unsafe fn __cpp2rust_init_globals() {}
