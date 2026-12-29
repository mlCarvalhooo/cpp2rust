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
pub unsafe fn conditional_log_0(
    mut verbose: i32,
    mut fmt: *const libc::c_char,
    __args: Box<[VaArg]>,
) -> Result<i32, Exc> {
    if (verbose != 0) {
        let mut ap: *const VaArg = ::std::ptr::null();
        ap = __args.as_ptr();
        let mut result: i32 = ap.arg::<i32>();
        return Ok(result);
    }
    return Ok(-1_i32);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(
        ((conditional_log_0(
            1,
            (c"%d".as_ptr().cast_mut()).cast_const(),
            Box::new([(42).into(),])
        )?) == (42))
    );
    assert!(
        ((conditional_log_0(
            0,
            (c"%d".as_ptr().cast_mut()).cast_const(),
            Box::new([(99).into(),])
        )?) == (-1_i32))
    );
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
