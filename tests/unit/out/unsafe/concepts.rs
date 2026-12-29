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
const _: () = assert!(true, "Small<int>");
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(int) == 4"
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Sized {
    __empty: u8,
}
impl Sized {
    pub unsafe fn size(this: LvalueRef<Self>) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *mut Sized);
        return Ok(4);
    }
}
pub unsafe fn is_small_0() -> Result<bool, Exc> {
    return Ok(true);
}
pub unsafe fn is_small_1() -> Result<bool, Exc> {
    return Ok(false);
}
pub unsafe fn has_size_2() -> Result<bool, Exc> {
    return Ok(true);
}
pub unsafe fn has_size_3() -> Result<bool, Exc> {
    return Ok(false);
}
pub unsafe fn pick_4(mut x: i32) -> Result<i32, Exc> {
    {
        return Ok(1);
    }
    return Ok(2);
}
pub unsafe fn pick_5(mut x: i64) -> Result<i32, Exc> {
    {}
    return Ok(2);
}
pub unsafe fn pick_6(mut x: f32) -> Result<i32, Exc> {
    {}
    return Ok(2);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    const _: () = assert!(!(false), "!Small<long>");;
    assert!((is_small_0()?));
    assert!((!(is_small_1()?)));
    assert!((true));
    assert!((!(false)));
    assert!((has_size_2()?));
    assert!((!(has_size_3()?)));
    assert!(((pick_4(1,)?) == (1)));
    assert!(((pick_5(1_i64,)?) == (2)));
    assert!(((pick_6(1_f32,)?) == (2)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
