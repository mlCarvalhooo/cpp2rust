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
    let mut arr1: [i32; 5] = [5, 2, 8, 1, 3];
    stable_sort(
        (&mut (arr1.as_mut_ptr())).bind_parameter_object(),
        (&mut (arr1.as_mut_ptr().offset((5) as isize))).bind_parameter_object(),
        (&mut (FnPtr::<fn(i32, i32) -> Result<bool, Exc>>::new(
            |mut x: i32, mut y: i32| -> Result<bool, Exc> {
                unsafe {
                    return Ok(((x) < (y)));
                }
            },
        )))
            .bind_parameter_object(),
    )?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
