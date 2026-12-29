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
pub unsafe fn double_it_0(mut x: i32) -> Result<i32, Exc> {
    return Ok(((x) * (2)));
}
pub unsafe fn triple_it_1(mut x: i32) -> Result<i32, Exc> {
    return Ok(((x) * (3)));
}
pub static mut g_op_2: std::cell::LazyCell<Option<unsafe fn(i32) -> Result<i32, Exc>>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn set_op_3(mut fn_: Option<unsafe fn(i32) -> Result<i32, Exc>>) -> Result<(), Exc> {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)) = fn_;
    Ok(())
}
pub unsafe fn call_op_4(mut x: i32) -> Result<i32, Exc> {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)).is_none() {
        return Ok((*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)).unwrap()(x)?);
    }
    return Ok(x);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((call_op_4(5,)?) == (5)));
    set_op_3(Some(double_it_0 as unsafe fn(i32) -> Result<i32, Exc>))?;
    assert!((!((*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)).is_none())));
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2))
            == (Some(double_it_0 as unsafe fn(i32) -> Result<i32, Exc>)))
    );
    assert!(((call_op_4(5,)?) == (10)));
    set_op_3(Some(triple_it_1 as unsafe fn(i32) -> Result<i32, Exc>))?;
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2))
            == (Some(triple_it_1 as unsafe fn(i32) -> Result<i32, Exc>)))
    );
    assert!(((call_op_4(5,)?) == (15)));
    set_op_3(None)?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)).is_none()));
    assert!(((call_op_4(5,)?) == (5)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const g_op_2);
}
