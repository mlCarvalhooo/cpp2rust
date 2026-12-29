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
pub static mut value_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 5 });
pub unsafe fn param_shadow_1(mut value: i32) -> Result<i32, Exc> {
    return Ok(((value) + (1)));
}
pub unsafe fn local_shadow_2() -> Result<i32, Exc> {
    let mut value: i32 = 99;
    return Ok(value);
}
pub unsafe fn read_global_3() -> Result<i32, Exc> {
    return Ok((*std::cell::LazyCell::force_mut(&mut *&raw mut value_0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((param_shadow_1(10,)?) == (11)));
    assert!(((local_shadow_2()?) == (99)));
    assert!(((read_global_3()?) == (5)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_0);
}
