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
pub unsafe fn double_it_0(mut x: *mut i32) -> Result<(), Exc> {
    (*x) *= 2;
    Ok(())
}
pub unsafe fn maybe_call_1(
    mut cb: Option<unsafe fn(*mut i32) -> Result<(), Exc>>,
    mut x: *mut i32,
) -> Result<(), Exc> {
    if !(cb).is_none() {
        (cb).unwrap()(x)?;
    }
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut a: i32 = 5;
    maybe_call_1(
        Some(double_it_0 as unsafe fn(*mut i32) -> Result<(), Exc>),
        (&mut a as *mut i32),
    )?;
    assert!(((a) == (10)));
    let mut b: i32 = 5;
    maybe_call_1(None, (&mut b as *mut i32))?;
    assert!(((b) == (5)));
    let mut fn_: Option<unsafe fn(*mut i32) -> Result<(), Exc>> = None;
    if !(!(fn_).is_none()) {
        fn_ = Some(double_it_0 as unsafe fn(*mut i32) -> Result<(), Exc>);
    }
    let mut c: i32 = 3;
    if !(fn_).is_none() {
        (fn_).unwrap()((&mut c as *mut i32))?;
    }
    assert!(((c) == (6)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
