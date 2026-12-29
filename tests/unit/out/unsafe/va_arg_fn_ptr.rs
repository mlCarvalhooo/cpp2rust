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
pub unsafe fn square_0(mut x: i32) -> Result<i32, Exc> {
    return Ok(((x) * (x)));
}
pub unsafe fn negate_1(mut x: i32) -> Result<i32, Exc> {
    return Ok(-x);
}
pub unsafe fn add_2(mut a: i32, mut b: i32) -> Result<i32, Exc> {
    return Ok(((a) + (b)));
}
pub unsafe fn apply_unary_3(mut x: i32, __args: Box<[VaArg]>) -> Result<i32, Exc> {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut fn_: Option<unsafe fn(i32) -> Result<i32, Exc>> = std::mem::transmute::<
        *mut ::libc::c_void,
        Option<unsafe fn(i32) -> Result<i32, Exc>>,
    >(ap.arg::<*mut ::libc::c_void>());
    let mut result: i32 = (fn_).unwrap()(x)?;
    return Ok(result);
}
pub unsafe fn apply_binary_4(mut a: i32, mut b: i32, __args: Box<[VaArg]>) -> Result<i32, Exc> {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut fn_: Option<unsafe fn(i32, i32) -> Result<i32, Exc>> = std::mem::transmute::<
        *mut ::libc::c_void,
        Option<unsafe fn(i32, i32) -> Result<i32, Exc>>,
    >(
        ap.arg::<*mut ::libc::c_void>(),
    );
    let mut result: i32 = (fn_).unwrap()(a, b)?;
    return Ok(result);
}
pub unsafe fn not_supported_5(
    mut ctx: *mut ::libc::c_void,
    mut fn_: Option<unsafe fn(i32) -> Result<i32, Exc>>,
    mut extra: *mut ::libc::c_void,
) -> Result<i32, Exc> {
    return Ok(-3_i32);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(
        ((apply_unary_3(
            5,
            Box::new([(Some(square_0 as unsafe fn(i32) -> Result<i32, Exc>)
                .map_or(::std::ptr::null_mut(), |f| f as *mut ::libc::c_void))
            .into(),])
        )?) == (25))
    );
    assert!(
        ((apply_unary_3(
            7,
            Box::new([(Some(negate_1 as unsafe fn(i32) -> Result<i32, Exc>)
                .map_or(::std::ptr::null_mut(), |f| f as *mut ::libc::c_void))
            .into(),])
        )?) == (-7_i32))
    );
    assert!(
        ((apply_binary_4(
            3,
            4,
            Box::new([(Some(add_2 as unsafe fn(i32, i32) -> Result<i32, Exc>)
                .map_or(::std::ptr::null_mut(), |f| f as *mut ::libc::c_void))
            .into(),])
        )?) == (7))
    );
    let mut dummy: i32 = 0;
    assert!(
        (({
            let _ctx: *mut ::libc::c_void = ((&mut dummy as *mut i32) as *mut ::libc::c_void);
            let _extra: *mut ::libc::c_void = ((&mut dummy as *mut i32) as *mut ::libc::c_void);
            not_supported_5(
                _ctx,
                Some(square_0 as unsafe fn(i32) -> Result<i32, Exc>),
                _extra,
            )?
        }) == (-3_i32))
    );
    let mut vu: Option<unsafe fn(i32, Box<[VaArg]>) -> Result<i32, Exc>> =
        Some(apply_unary_3 as unsafe fn(i32, Box<[VaArg]>) -> Result<i32, Exc>);
    assert!(
        (((vu).unwrap()(
            6,
            Box::new([(Some(square_0 as unsafe fn(i32) -> Result<i32, Exc>)
                .map_or(::std::ptr::null_mut(), |f| f as *mut ::libc::c_void))
            .into(),])
        )?) == (36))
    );
    let mut vb: Option<unsafe fn(i32, i32, Box<[VaArg]>) -> Result<i32, Exc>> = std::mem::transmute::<
        Option<unsafe fn(i32, Box<[VaArg]>) -> Result<i32, Exc>>,
        Option<unsafe fn(i32, i32, Box<[VaArg]>) -> Result<i32, Exc>>,
    >(Some(
        apply_unary_3 as unsafe fn(i32, Box<[VaArg]>) -> Result<i32, Exc>,
    ));
    vu = std::mem::transmute::<
        Option<unsafe fn(i32, i32, Box<[VaArg]>) -> Result<i32, Exc>>,
        Option<unsafe fn(i32, Box<[VaArg]>) -> Result<i32, Exc>>,
    >(vb);
    assert!(
        (((vu).unwrap()(
            2,
            Box::new([(Some(negate_1 as unsafe fn(i32) -> Result<i32, Exc>)
                .map_or(::std::ptr::null_mut(), |f| f as *mut ::libc::c_void))
            .into(),])
        )?) == (-2_i32))
    );
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
