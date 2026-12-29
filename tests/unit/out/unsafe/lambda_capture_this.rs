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
    pub step: i32,
}
impl S {
    pub unsafe fn add(this: LvalueRef<Self>, mut k: i32) -> Result<(), Exc> {
        let this = (this.as_ptr() as *mut S);
        (*this).n += k;
        Ok(())
    }
    pub unsafe fn scaled(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *const S);
        return Ok((((*this).n) * ((*this).step)));
    }
    pub unsafe fn bump(this: LvalueRef<Self>, mut by: i32) -> Result<(), Exc> {
        let this = (this.as_ptr() as *mut S);
        let mut inc: FnPtr<fn(i32) -> Result<(), Exc>> = lambda!(
            {
                let this_: *mut S = this;
            },
            |mut k: i32| -> Result<(), Exc> {
                (*this_).n += k;
                Ok(())
            }
        );
        inc.call(by)?;
        inc.call(by)?;
        Ok(())
    }
    pub unsafe fn bump_via_method(this: LvalueRef<Self>, mut by: i32) -> Result<(), Exc> {
        let this = (this.as_ptr() as *mut S);
        let mut inc: FnPtr<fn(i32) -> Result<(), Exc>> = lambda!(
            {
                let this_: *mut S = this;
            },
            |mut k: i32| -> Result<(), Exc> {
                S::add(LvalueRef::bind(&raw mut (*this_)), k)?;
                Ok(())
            }
        );
        inc.call(by)?;
        Ok(())
    }
    pub unsafe fn read_scaled(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *const S);
        let mut get: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
            {
                let this_: *const S = this;
            },
            || -> Result<i32, Exc> {
                return Ok(S::scaled(LvalueRef::bind(&raw const (*this_)))?);
            }
        );
        return Ok(get.call()?);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut s: S = S { n: 0, step: 2 };
    S::bump(LvalueRef::bind(&raw mut s), 3)?;
    assert!(((s.n) == (6)));
    S::bump_via_method(LvalueRef::bind(&raw mut s), 4)?;
    assert!(((s.n) == (10)));
    assert!(((S::read_scaled(LvalueRef::bind(&raw const s),)?) == (20)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
