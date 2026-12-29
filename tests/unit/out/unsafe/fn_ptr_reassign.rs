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
pub unsafe fn add_0(mut a: i32, mut b: i32) -> Result<i32, Exc> {
    return Ok(((a) + (b)));
}
pub unsafe fn sub_1(mut a: i32, mut b: i32) -> Result<i32, Exc> {
    return Ok(((a) - (b)));
}
pub unsafe fn mul_2(mut a: i32, mut b: i32) -> Result<i32, Exc> {
    return Ok(((a) * (b)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut fn_: Option<unsafe fn(i32, i32) -> Result<i32, Exc>> =
        Some(add_0 as unsafe fn(i32, i32) -> Result<i32, Exc>);
    assert!((((fn_).unwrap()(3, 4,)?) == (7)));
    fn_ = Some(sub_1 as unsafe fn(i32, i32) -> Result<i32, Exc>);
    assert!((((fn_).unwrap()(10, 3,)?) == (7)));
    fn_ = Some(mul_2 as unsafe fn(i32, i32) -> Result<i32, Exc>);
    assert!((((fn_).unwrap()(6, 7,)?) == (42)));
    fn_ = None;
    assert!(((fn_).is_none()));
    fn_ = Some(add_0 as unsafe fn(i32, i32) -> Result<i32, Exc>);
    assert!((!((fn_).is_none())));
    assert!((((fn_).unwrap()(1, 1,)?) == (2)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
