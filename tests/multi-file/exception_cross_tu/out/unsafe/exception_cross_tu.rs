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
pub unsafe fn twice_0(mut x: i32) -> Result<i32, Exc> {
    return Ok(((check_1(x)?) * (2)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (twice_0(1)?));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (try_check_2(Some(twice_0 as unsafe fn(i32) -> Result<i32, Exc>), 0)?),
    );
    return Ok(0);
}
pub unsafe fn check_1(mut x: i32) -> Result<i32, Exc> {
    if ((x) == (0)) {
        return Err(Exc::Int(Rc::new(RefCell::new(5))));
    }
    return Ok(x);
}
pub unsafe fn try_check_2(
    mut fn_: Option<unsafe fn(i32) -> Result<i32, Exc>>,
    mut x: i32,
) -> Result<i32, Exc> {
    match 'try_0: {
        return Ok(propagate!(break 'try_0, (fn_).unwrap()(x,)));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            return Ok(e);
        }
        Err(__exc) => return Err(__exc),
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {}
