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
pub static mut factor_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
pub unsafe fn scaled_1(mut v: i32) -> Result<i32, Exc> {
    return Ok(((v) * (*std::cell::LazyCell::force_mut(&mut *&raw mut factor_0))));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(
        ((&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut factor_0)) as *const i32)
            != (b_factor_address_2()?))
    );
    assert!(((Some(scaled_1 as unsafe fn(i32) -> Result<i32, Exc>)) == (b_scaled_address_3()?)));
    assert!(((scaled_1(2,)?) == (6)));
    assert!(((b_scaled_4(2,)?) == (6)));
    return Ok(0);
}
pub unsafe fn b_factor_address_2() -> Result<*const i32, Exc> {
    return Ok(
        (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut factor_0)) as *const i32),
    );
}
pub unsafe fn b_scaled_address_3() -> Result<Option<unsafe fn(i32) -> Result<i32, Exc>>, Exc> {
    return Ok((Some(scaled_1 as unsafe fn(i32) -> Result<i32, Exc>)));
}
pub unsafe fn b_scaled_4(mut v: i32) -> Result<i32, Exc> {
    return Ok(scaled_1(v)?);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const factor_0);
}
