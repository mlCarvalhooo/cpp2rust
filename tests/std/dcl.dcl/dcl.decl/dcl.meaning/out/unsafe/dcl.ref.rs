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
    let mut y: i32 = 2;
    let alias: *mut i32 = &mut x;
    (*alias) = y;
    assert!(((x) == (2)));
    assert!(((alias) == (&mut x as *mut i32)));
    y = 9;
    assert!(((*alias) == (2)));
    Ok(())
}
pub unsafe fn test_1() -> Result<(), Exc> {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let mut pointer: *mut i32 = (&mut x as *mut i32);
    let alias: *mut *mut i32 = &mut pointer;
    (*alias) = (&mut y as *mut i32);
    assert!(((pointer) == (&mut y as *mut i32)));
    (*(*alias)) = 7;
    assert!(((y) == (7)));
    assert!(((x) == (1)));
    Ok(())
}
pub unsafe fn assign_through_2(target: LvalueRef<i32>, mut value: i32) -> Result<(), Exc> {
    let target = (target.as_ptr() as *mut i32);
    (*target) = value;
    Ok(())
}
pub unsafe fn as_lvalue_reference_3(target: LvalueRef<i32>) -> Result<LvalueRef<i32>, Exc> {
    let target = (target.as_ptr() as *mut i32);
    return Ok(LvalueRef::bind(target));
}
pub unsafe fn test_4() -> Result<(), Exc> {
    let mut x: i32 = 1;
    assign_through_2(LvalueRef::bind(&mut x), 5)?;
    assert!(((x) == (5)));
    let lvalue_of_lvalue: *mut i32 = &mut x;
    let rvalue_of_lvalue: *mut i32 = &mut x;
    let lvalue_of_rvalue: *mut i32 = &mut x;
    (*lvalue_of_lvalue) = 6;
    assert!(((x) == (6)));
    (*rvalue_of_lvalue) = 7;
    assert!(((x) == (7)));
    (*lvalue_of_rvalue) = 8;
    assert!(((x) == (8)));
    assert!(((lvalue_of_lvalue) == (&mut x as *mut i32)));
    assert!(((rvalue_of_lvalue) == (&mut x as *mut i32)));
    assert!(((lvalue_of_rvalue) == (&mut x as *mut i32)));
    (*((as_lvalue_reference_3(LvalueRef::bind(&mut x))?).as_ptr() as *mut i32)) = 9;
    assert!(((x) == (9)));
    Ok(())
}
pub unsafe fn take_5(value: RvalueRef<i32>) -> Result<i32, Exc> {
    let value = (value.as_ptr() as *mut i32);
    return Ok((*value));
}
pub unsafe fn test_6() -> Result<(), Exc> {
    let mut x: i32 = 4;
    assert!(((take_5(RvalueRef::bind(&mut x),)?) == (4)));
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                _ = temporary!(__tmp_0 = 11);
                take_5(RvalueRef::bind(&mut __tmp_0))?
            }) == (11))
        )
    };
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
    test_1()?;
    test_4()?;
    test_6()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
