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
pub unsafe fn bump_0(mut arg: *mut ::libc::c_void) -> Result<i32, Exc> {
    let mut value: *mut i32 = (arg as *mut i32);
    (*value) += 1;
    return Ok((*value));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut value: i32 = 41;
    let mut opaque: *mut ::libc::c_void = ((&mut value as *mut i32) as *mut ::libc::c_void);
    let mut typed: *mut i32 = (opaque as *mut i32);
    assert!(((bump_0(opaque,)?) == (42)));
    assert!(((*typed) == (42)));
    (*typed) = 7;
    assert!(((value) == (7)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
