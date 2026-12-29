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
pub struct Point {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn set_0(mut ref_: *mut i32, mut val: i32) -> Result<(), Exc> {
    (*(ref_)) = val;
    Ok(())
}
pub unsafe fn read_1(mut ref_: *mut i32) -> Result<i32, Exc> {
    let r: *mut i32 = (ref_);
    return Ok((*r));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut i1: i32 = 10;
    let mut ref_1: *mut i32 = (&mut i1).bind_lvalue().as_ptr();
    (*(ref_1)) = 20;
    let i2: *mut i32 = (ref_1);
    (*i2) += 5;
    _ = write!((*libcc2rs::cout_unsafe()), "{:}\n", i1,);
    let mut i3: i32 = 1;
    let mut i4: i32 = 2;
    let mut ref_3: *mut i32 = (&mut i3).bind_lvalue().as_ptr();
    let mut ref_4: *mut i32 = (&mut i4).bind_lvalue().as_ptr();
    (*(ref_3)) = (*(ref_4));
    _ = write!((*libcc2rs::cout_unsafe()), "{:} {:}\n", i3, i4,);
    set_0(ref_1, 99)?;
    _ = write!((*libcc2rs::cout_unsafe()), "{:} ", i1,);
    _ = write!((*libcc2rs::cout_unsafe()), "{:}\n", read_1(ref_1,)?,);
    let mut point: Point = Point { x: 3, y: 4 };
    let mut point_ref: *mut Point = (&mut point).bind_lvalue().as_ptr();
    (*(point_ref)).x = 30;
    (*(point_ref)).y = 40;
    _ = write!((*libcc2rs::cout_unsafe()), "{:} {:}\n", point.x, point.y,);
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
