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
pub unsafe fn fatorial_0(mut n: i32) -> Result<i32, Exc> {
    if ((n) == (0)) {
        return Ok(1);
    }
    return Ok(((n) * (fatorial_0(((n) - (1)))?)));
}
pub unsafe fn fatorial_by_ref_1(n: LvalueRef<i32>) -> Result<(), Exc> {
    let n = (n.as_ptr() as *mut i32);
    if ((*n) == (1)) {
        (*n) *= 1;
        return Ok(());
    }
    let mut n_1: i32 = ((*n) - (1));
    fatorial_by_ref_1(LvalueRef::bind(&mut n_1))?;
    (*n) *= n_1;
    Ok(())
}
pub unsafe fn fatorial_by_ptr_2(mut n: *mut i32) -> Result<(), Exc> {
    if ((*n) == (1)) {
        (*n) *= 1;
        return Ok(());
    }
    let mut n_1: i32 = ((*n) - (1));
    fatorial_by_ptr_2((&mut n_1 as *mut i32))?;
    (*n) *= n_1;
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut n1: i32 = 2;
    fatorial_by_ptr_2((&mut n1 as *mut i32))?;
    let mut n: i32 = ((n1) + (1));
    fatorial_by_ref_1(LvalueRef::bind(&mut n))?;
    assert!(((fatorial_0(n,)?) == (720)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
