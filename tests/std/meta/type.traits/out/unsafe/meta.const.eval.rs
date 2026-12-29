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
pub unsafe fn pick_0() -> Result<i32, Exc> {
    return Ok(if false { 1 } else { 2 });
}
pub unsafe fn test_1() -> Result<(), Exc> {
    let compile_time: bool = true;
    assert!((compile_time));
    let mut run_time: bool = false;
    assert!((!(run_time)));
    assert!(((pick_0()?) == (2)));
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    test_1()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
