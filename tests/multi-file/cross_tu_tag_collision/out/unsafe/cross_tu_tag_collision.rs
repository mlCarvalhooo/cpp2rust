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
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct widget {
    pub id: i32,
}
pub unsafe fn a_value_0() -> Result<i32, Exc> {
    let mut w: widget = <widget>::default();
    w.id = 11;
    return Ok(w.id);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((a_value_0()?) == (11)));
    assert!(((b_value_1()?) == (2)));
    return Ok(0);
}
pub type widget_enum = u32;
pub const widget_enum_WIDGET_A: widget_enum = 0;
pub const widget_enum_WIDGET_B: widget_enum = 1;
pub const widget_enum_WIDGET_C: widget_enum = 2;
pub unsafe fn b_value_1() -> Result<i32, Exc> {
    let mut w: widget_enum = widget_enum_WIDGET_C;
    return Ok((w as i32));
}
pub unsafe fn __cpp2rust_init_globals() {}
