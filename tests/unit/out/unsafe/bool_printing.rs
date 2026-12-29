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
pub unsafe fn foo_0() -> Result<bool, Exc> {
    return Ok(true);
}
pub unsafe fn bar_1() -> Result<bool, Exc> {
    return Ok(true);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut i1: i32 = 0;
    let mut i2: i32 = 1;
    _ = write!((*libcc2rs::cout_unsafe()), "{:}\n", (true as u8),);
    _ = write!((*libcc2rs::cout_unsafe()), "{:}\n", (false as u8),);
    _ = write!((*libcc2rs::cout_unsafe()), "{:}\n", (((i1) != (i2)) as u8),);
    _ = write!((*libcc2rs::cout_unsafe()), "{:}\n", (((i1) == (i2)) as u8),);
    _ = write!((*libcc2rs::cout_unsafe()), "{:}\n", (foo_0()? as u8),);
    _ = write!((*libcc2rs::cout_unsafe()), "{:}\n", (bar_1()? as u8),);
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
