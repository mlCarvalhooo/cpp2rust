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
pub unsafe fn null_0(mut p: *mut *mut i32) -> Result<(), Exc> {
    (*p) = std::ptr::null_mut();
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut x: i32 = 1;
    let mut p: *mut i32 = (&mut x as *mut i32);
    null_0((&mut p as *mut *mut i32))?;
    let r: *mut i32 = &mut (*p);
    return Ok((*r));
}
pub unsafe fn __cpp2rust_init_globals() {}
