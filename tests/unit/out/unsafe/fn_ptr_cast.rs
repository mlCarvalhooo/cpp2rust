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
pub unsafe fn test_roundtrip_1() -> Result<(), Exc> {
    let mut fn_: Option<unsafe fn(i32) -> Result<i32, Exc>> =
        Some(double_it_0 as unsafe fn(i32) -> Result<i32, Exc>);
    assert!((((fn_).unwrap()(5,)?) == (10)));
    let mut gfn: Option<unsafe fn() -> Result<(), Exc>> = std::mem::transmute::<
        Option<unsafe fn(i32) -> Result<i32, Exc>>,
        Option<unsafe fn() -> Result<(), Exc>>,
    >(fn_);
    assert!((!((gfn).is_none())));
    let mut fn2: Option<unsafe fn(i32) -> Result<i32, Exc>> = std::mem::transmute::<
        Option<unsafe fn() -> Result<(), Exc>>,
        Option<unsafe fn(i32) -> Result<i32, Exc>>,
    >(gfn);
    assert!((((fn2).unwrap()(5,)?) == (10)));
    assert!(((fn2) == (fn_)));
    Ok(())
}
pub unsafe fn test_double_cast_2() -> Result<(), Exc> {
    let mut fn_: Option<unsafe fn(i32) -> Result<i32, Exc>> =
        Some(double_it_0 as unsafe fn(i32) -> Result<i32, Exc>);
    let mut fn2: Option<unsafe fn(i32) -> Result<i32, Exc>> = std::mem::transmute::<
        Option<unsafe fn() -> Result<(), Exc>>,
        Option<unsafe fn(i32) -> Result<i32, Exc>>,
    >(std::mem::transmute::<
        Option<unsafe fn(i32) -> Result<i32, Exc>>,
        Option<unsafe fn() -> Result<(), Exc>>,
    >(fn_));
    assert!((((fn2).unwrap()(5,)?) == (10)));
    assert!(((fn2) == (fn_)));
    Ok(())
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Command {
    pub data: *mut ::libc::c_void,
}
pub unsafe fn test_void_ptr_to_fn_3() -> Result<(), Exc> {
    let mut cmd: Command = <Command>::default();
    cmd.data = std::mem::transmute::<Option<unsafe fn(i32) -> Result<i32, Exc>>, *mut ::libc::c_void>(
        Some(double_it_0 as unsafe fn(i32) -> Result<i32, Exc>),
    );
    let mut fn_: Option<unsafe fn(i32) -> Result<i32, Exc>> = std::mem::transmute::<
        *mut ::libc::c_void,
        Option<unsafe fn(i32) -> Result<i32, Exc>>,
    >(cmd.data);
    assert!((((fn_).unwrap()(5,)?) == (10)));
    Ok(())
}
pub unsafe fn add_offset_4(mut base: *mut i32, mut offset: i32) -> Result<i32, Exc> {
    return Ok(((*base) + (offset)));
}
pub unsafe fn test_call_through_cast_5() -> Result<(), Exc> {
    let mut gfn: Option<unsafe fn(*mut ::libc::c_void, i32) -> Result<i32, Exc>> =
        std::mem::transmute::<
            Option<unsafe fn(*mut i32, i32) -> Result<i32, Exc>>,
            Option<unsafe fn(*mut ::libc::c_void, i32) -> Result<i32, Exc>>,
        >(Some(
            add_offset_4 as unsafe fn(*mut i32, i32) -> Result<i32, Exc>,
        ));
    let mut val: i32 = 100;
    let mut result: i32 = (gfn).unwrap()(((&mut val as *mut i32) as *mut ::libc::c_void), 42)?;
    assert!(((result) == (142)));
    Ok(())
}
pub unsafe fn test_null_cast_6() -> Result<(), Exc> {
    let mut fn_: Option<unsafe fn(i32) -> Result<i32, Exc>> = None;
    let mut gfn: Option<unsafe fn() -> Result<(), Exc>> = std::mem::transmute::<
        Option<unsafe fn(i32) -> Result<i32, Exc>>,
        Option<unsafe fn() -> Result<(), Exc>>,
    >(fn_);
    assert!(((gfn).is_none()));
    assert!(
        ((std::mem::transmute::<
            Option<unsafe fn() -> Result<(), Exc>>,
            Option<unsafe fn(i32) -> Result<i32, Exc>>,
        >(gfn))
        .is_none())
    );
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    test_roundtrip_1()?;
    test_double_cast_2()?;
    test_void_ptr_to_fn_3()?;
    test_call_through_cast_5()?;
    test_null_cast_6()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
