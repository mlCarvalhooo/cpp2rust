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
pub unsafe fn check_0(mut x: i32) -> Result<i32, Exc> {
    if ((x) == (0)) {
        return Err(Exc::Int(Rc::new(RefCell::new(0))));
    }
    return Ok(x);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Checked {
    pub value: i32,
}
impl Checked {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(check_0(value).expect("unsupported exception"));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    match 'try_0: {
        object!(a, Checked::constructor_1(1));
        object!(
            b,
            Checked::constructor_1(propagate!(break 'try_0, check_0(0,)))
        );
        return Ok(1);
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            libc::printf(c"caught\n".as_ptr() as *const libc::c_char);
        }
        Err(__exc) => return Err(__exc),
    }
    match 'try_0: {
        object!(a, Checked::constructor_1(0));
        return Ok(1);
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {}
        Err(__exc) => return Err(__exc),
    }
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
