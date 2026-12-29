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
pub unsafe fn write_ulong_0(mut p: *mut u64) -> Result<(), Exc> {
    (*p) = 42_u64;
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut x: usize = 0_usize;
    write_ulong_0(((&mut x as *mut usize) as *mut usize).cast::<u64>())?;
    assert!(((x) == (42_usize)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
