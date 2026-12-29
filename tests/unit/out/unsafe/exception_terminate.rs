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
pub static mut global_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { check_0(1).unwrap() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Guard {
    pub x: i32,
}
impl Guard {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).x).write(x);
    }
}
impl Destructible for Guard {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Guard);
        check_0((*this).x).unwrap();
    }
}
pub unsafe fn never_throws_2(mut x: i32) -> Result<i32, Exc> {
    match 'try_0: {
        propagate!(break 'try_0, check_0(x,));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Char(__object)) => {
            return Ok(1);
        }
        Err(__exc) => panic!("uncaught exception: {:?}", __exc),
    }
    return Ok(check_0(x).unwrap());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    check_0((*std::cell::LazyCell::force_mut(&mut *&raw mut global_1)))?;
    {
        object!(guard, Guard::constructor_1(1));
    }
    match 'try_0: {
        propagate!(break 'try_0, never_throws_2(1,));
        propagate!(break 'try_0, never_throws_2(0,));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            libc::printf(c"not reached\n".as_ptr() as *const libc::c_char);
        }
        Err(__exc) => return Err(__exc),
    }
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_1);
}
