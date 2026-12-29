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
pub unsafe fn twice_1(mut x: i32) -> Result<i32, Exc> {
    return Ok(((2) * (x)));
}
pub unsafe fn call_ref_2(
    f: Option<unsafe fn(i32) -> Result<i32, Exc>>,
    mut x: i32,
) -> Result<i32, Exc> {
    return Ok((f).unwrap()(x)?);
}
pub unsafe fn call_deduced_3(
    f: Option<unsafe fn(i32) -> Result<i32, Exc>>,
    mut x: i32,
) -> Result<i32, Exc> {
    return Ok((f).unwrap()(x)?);
}
pub unsafe fn call_forwarded_4(
    f: Option<unsafe fn(i32) -> Result<i32, Exc>>,
    mut x: i32,
) -> Result<i32, Exc> {
    return Ok((f).unwrap()(x)?);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder {
    pub f: Option<unsafe fn(i32) -> Result<i32, Exc>>,
}
impl Holder {
    pub unsafe fn run(this: LvalueRef<Const<Self>>, mut x: i32) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *const Holder);
        return Ok(((*this).f).unwrap()(x)?);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((call_ref_2(Some(square_0 as unsafe fn(i32) -> Result<i32, Exc>), 3,)?) == (9)));
    assert!(((call_ref_2(Some(twice_1 as unsafe fn(i32) -> Result<i32, Exc>), 3,)?) == (6)));
    let r: Option<unsafe fn(i32) -> Result<i32, Exc>> =
        Some(square_0 as unsafe fn(i32) -> Result<i32, Exc>);
    assert!((((r).unwrap()(4,)?) == (16)));
    assert!(((call_ref_2(r, 5,)?) == (25)));
    assert!(((call_deduced_3(Some(twice_1 as unsafe fn(i32) -> Result<i32, Exc>), 7,)?) == (14)));
    assert!(
        ((call_forwarded_4(Some(square_0 as unsafe fn(i32) -> Result<i32, Exc>), 6,)?) == (36))
    );
    let mut h: Holder = Holder {
        f: Some(twice_1 as unsafe fn(i32) -> Result<i32, Exc>),
    };
    assert!(((Holder::run(LvalueRef::bind(&raw const h), 8,)?) == (16)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
