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
pub unsafe fn classify_0(mut x: *mut i32) -> Result<i32, Exc> {
    {
        return Ok((*x));
    }
    return Ok(1);
}
pub unsafe fn classify_1(mut x: i64) -> Result<i32, Exc> {
    {
        {
            return Ok(2);
        }
    }
    return Ok(1);
}
pub unsafe fn classify_2(mut x: i32) -> Result<i32, Exc> {
    {
        {}
    }
    return Ok(1);
}
pub unsafe fn keep_both_3(mut x: i32) -> Result<i32, Exc> {
    {
        return Ok(((x) + (1)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn widen_4(mut v: u32) -> Result<u64, Exc> {
    {}
    return Ok((v as u64));
}
pub unsafe fn widen_5(mut v: u64) -> Result<u64, Exc> {
    {
        let mut hi: u64 = v;
        hi <<= 32;
        return Ok(hi);
    }
    return Ok(v);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut v: i32 = 7;
    assert!(((classify_0((&mut v as *mut i32),)?) == (7)));
    assert!(((classify_1(1_i64,)?) == (2)));
    assert!(((classify_2(1,)?) == (1)));
    assert!(((keep_both_3(1,)?) == (2)));
    assert!(((widen_4(1_u32,)?) == (1_u64)));
    assert!(((widen_5(1_u64,)?) == (4294967296_u64)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
