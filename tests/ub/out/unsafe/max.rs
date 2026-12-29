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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let a: *const i32 = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            _ = temporary!(__tmp_0 = 1);
            _ = temporary!(__tmp_1 = 2);
            {
                let __a: *const _ = (&mut __tmp_0);
                let __b: *const _ = (&mut __tmp_1);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }
        }
    };
    let b: *const i32 = {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            _ = temporary!(__tmp_2 = 1);
            _ = temporary!(__tmp_3 = 2);
            {
                let __a: *const _ = (&mut __tmp_2);
                let __b: *const _ = (&mut __tmp_3);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }
        }
    };
    return Ok((((*a) == (*b)) as i32));
}
pub unsafe fn __cpp2rust_init_globals() {}
