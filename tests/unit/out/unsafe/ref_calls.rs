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
pub unsafe fn bar_0() -> Result<i32, Exc> {
    return Ok(1);
}
pub unsafe fn foo_1(x: LvalueRef<i32>) -> Result<LvalueRef<i32>, Exc> {
    let x = (x.as_ptr() as *mut i32);
    return Ok(LvalueRef::bind(x));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut x: i32 = 5;
    let mut y: i32 = (*((foo_1(LvalueRef::bind(&mut x))?).as_ptr() as *mut i32));
    let z: *mut i32 = ((foo_1(LvalueRef::bind(&mut x))?).as_ptr() as *mut i32);
    assert!(
        (((((*((foo_1(LvalueRef::bind(&mut x),)?).as_ptr() as *mut i32))
            + (*((foo_1(LvalueRef::bind(&mut y),)?).as_ptr() as *mut i32)))
            + (*((foo_1(LvalueRef::bind(z),)?).as_ptr() as *mut i32)))
            + (bar_0()?))
            == (16))
    );
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
