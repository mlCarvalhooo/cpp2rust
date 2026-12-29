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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inner {
    pub x: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub data: [i32; 3],
    pub inner: Inner,
}
pub unsafe fn operator_deref_0(s: LvalueRef<S>) -> Result<LvalueRef<Inner>, Exc> {
    let s = (s.as_ptr() as *mut S);
    return Ok(LvalueRef::bind(&mut (*s).inner));
}
pub unsafe fn operator_addr_1(s: LvalueRef<S>) -> Result<*mut i32, Exc> {
    let s = (s.as_ptr() as *mut S);
    return Ok((&mut (*s).data[(0) as usize] as *mut i32));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut s: S = S {
        data: [1, 2, 3],
        inner: Inner { x: 9 },
    };
    assert!(
        (((*(({
            let _s: *mut S = &mut s;
            operator_deref_0(LvalueRef::bind(_s))?
        })
        .as_ptr() as *mut Inner))
            .x)
            == (9))
    );
    (*(({
        let _s: *mut S = &mut s;
        operator_deref_0(LvalueRef::bind(_s))?
    })
    .as_ptr() as *mut Inner))
        .x = 10;
    assert!(((s.inner.x) == (10)));
    let mut p: *mut i32 = ({
        let _s: *mut S = &mut s;
        operator_addr_1(LvalueRef::bind(_s))?
    });
    assert!(((*p) == (1)));
    (*p) = 5;
    assert!(((s.data[(0) as usize]) == (5)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
