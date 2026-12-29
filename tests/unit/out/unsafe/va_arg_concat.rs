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
pub unsafe fn sum_ints_0(mut first: i32, __args: Box<[VaArg]>) -> Result<i32, Exc> {
    let mut args: *const VaArg = ::std::ptr::null();
    let mut total: i32 = first;
    args = __args.as_ptr();
    let mut val: i32 = 0_i32;
    'loop_: while (({
        val = args.arg::<i32>();
        val
    }) != (0))
    {
        total += val;
    }
    return Ok(total);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(
        ((sum_ints_0(
            1,
            Box::new([(2).into(), (3).into(), (4).into(), (0).into(),])
        )?) == (10))
    );
    assert!(((sum_ints_0(100, Box::new([(0).into(),]))?) == (100)));
    assert!(
        ((sum_ints_0(
            5,
            Box::new([(5).into(), (5).into(), (5).into(), (5).into(), (0).into(),])
        )?) == (25))
    );
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
