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
pub unsafe fn test_0() -> Result<(), Exc> {
    let mut x: i32 = 1;
    let read_only: *const i32 = &x;
    let unstable: *mut i32 = &mut x;
    let read_only_unstable: *const i32 = &x;
    (*unstable) = 2;
    assert!(((*read_only) == (2)));
    assert!(((*read_only_unstable) == (2)));
    assert!(((read_only) == ((&mut x as *mut i32).cast_const())));
    assert!(((unstable) == (&mut x as *mut i32)));
    assert!(((read_only_unstable) == ((&mut x as *mut i32).cast_const())));
    Ok(())
}
pub unsafe fn which_1(_a0: LvalueRef<i32>) -> Result<i32, Exc> {
    let _a0 = (_a0.as_ptr() as *mut i32);
    return Ok(1);
}
pub unsafe fn which_2(_a0: LvalueRef<Const<i32>>) -> Result<i32, Exc> {
    let _a0 = (_a0.as_ptr() as *const i32);
    return Ok(2);
}
pub unsafe fn which_3(_a0: LvalueRef<Volatile<i32>>) -> Result<i32, Exc> {
    let _a0 = (_a0.as_ptr() as *mut i32);
    return Ok(3);
}
pub unsafe fn which_4(_a0: LvalueRef<Const<Volatile<i32>>>) -> Result<i32, Exc> {
    let _a0 = (_a0.as_ptr() as *const i32);
    return Ok(4);
}
pub unsafe fn test_5() -> Result<(), Exc> {
    let mut plain: i32 = 0;
    let read_only: i32 = 0;
    let mut unstable: i32 = 0;
    let read_only_unstable: i32 = 0;
    assert!(((which_1(LvalueRef::bind(&mut plain),)?) == (1)));
    assert!(((which_2(LvalueRef::bind(&read_only),)?) == (2)));
    assert!(((which_3(LvalueRef::bind(&mut unstable),)?) == (3)));
    assert!(((which_4(LvalueRef::bind(&read_only_unstable),)?) == (4)));
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    test_0()?;
    test_5()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
