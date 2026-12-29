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
pub unsafe fn extract_nth_0(mut n: i32, mut ap: *const VaArg) -> Result<i32, Exc> {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                ap.arg::<i32>();
            }
            i.postfix_inc();
        }
    }
    return Ok(ap.arg::<i32>());
}
pub unsafe fn middle_layer_1(mut n: i32, mut ap: *const VaArg) -> Result<i32, Exc> {
    return Ok(extract_nth_0(n, ap)?);
}
pub unsafe fn top_level_2(mut n: i32, __args: Box<[VaArg]>) -> Result<i32, Exc> {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut result: i32 = middle_layer_1(n, ap)?;
    return Ok(result);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(
        ((top_level_2(
            2,
            Box::new([(100).into(), (200).into(), (300).into(), (400).into(),])
        )?) == (300))
    );
    assert!(((top_level_2(0, Box::new([(42).into(), (99).into(),]))?) == (42)));
    assert!(
        ((top_level_2(
            3,
            Box::new([(1).into(), (2).into(), (3).into(), (4).into(),])
        )?) == (4))
    );
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
