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
pub struct S {
    pub n: i32,
}
impl S {
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *const S);
        return Ok((((*this).n) * (2)));
    }
    pub unsafe fn modify_copy(this: LvalueRef<Self>) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *mut S);
        let mut f: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
            {
                let this_: S = (*this);
            },
            || -> Result<i32, Exc> {
                (*(&raw mut this_)).n += 10;
                return Ok((*(&raw mut this_)).n);
            }
        );
        let mut r: i32 = f.call()?;
        return Ok((((r) * (100)) + ((*this).n)));
    }
    pub unsafe fn snapshot(this: LvalueRef<Self>) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *mut S);
        let mut f: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
            {
                let this_: S = (*this);
            },
            || -> Result<i32, Exc> {
                return Ok(S::twice(LvalueRef::bind(&raw const (*(&raw mut this_))))?);
            }
        );
        (*this).n = 99;
        return Ok(f.call()?);
    }
    pub unsafe fn mixed(this: LvalueRef<Self>, mut k: i32) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *mut S);
        let mut f: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
            {
                let this_: S = (*this);
                let k: i32 = k;
            },
            || -> Result<i32, Exc> {
                return Ok((((*(&raw mut this_)).n) + (k)));
            }
        );
        (*this).n = 0;
        return Ok(f.call()?);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut s: S = S { n: 1 };
    assert!(((S::modify_copy(LvalueRef::bind(&raw mut s),)?) == (1101)));
    assert!(((s.n) == (1)));
    assert!(((S::snapshot(LvalueRef::bind(&raw mut s),)?) == (2)));
    assert!(((s.n) == (99)));
    assert!(((S::mixed(LvalueRef::bind(&raw mut s), 1,)?) == (100)));
    assert!(((s.n) == (0)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
