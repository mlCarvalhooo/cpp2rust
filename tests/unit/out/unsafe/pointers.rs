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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Test {
    pub x: i32,
}
impl Test {
    pub unsafe fn inc(this: LvalueRef<Self>) -> Result<(), Exc> {
        let this = (this.as_ptr() as *mut Test);
        (*this).x.postfix_inc();
        Ok(())
    }
    pub unsafe fn dec(this: LvalueRef<Self>) -> Result<(), Exc> {
        let this = (this.as_ptr() as *mut Test);
        (*this).x.postfix_dec();
        Ok(())
    }
    pub unsafe fn as_ptr(this: LvalueRef<Self>) -> Result<*mut i32, Exc> {
        let this = (this.as_ptr() as *mut Test);
        return Ok((&mut (*this).x as *mut i32));
    }
    pub unsafe fn update(this: LvalueRef<Self>, mut x: i32, mut y: i32) -> Result<(), Exc> {
        let this = (this.as_ptr() as *mut Test);
        (*this).x = ((x) + (y));
        Ok(())
    }
}
pub unsafe fn Update_0(mut t: *mut Test) -> Result<*mut Test, Exc> {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    x.prefix_inc();
    Test::update(LvalueRef::bind(&raw mut (*t)), x, y)?;
    x = (*t).x;
    y = (*t).x;
    Test::update(LvalueRef::bind(&raw mut (*t)), x, y)?;
    return Ok(t);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut t1: Test = Test { x: 100 };
    let mut t2: *mut Test = Update_0((&mut t1 as *mut Test))?;
    let mut t3: *mut Test = std::ptr::null_mut();
    t3 = t2;
    (*t3).x = 15;
    (*Test::as_ptr(LvalueRef::bind(&raw mut (*t3)))?) += 10;
    assert!((((((*t3).x) + ((*t2).x)) + (t1.x)) == (75)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
