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
pub struct Static {
    __empty: u8,
}
impl Static {
    pub unsafe fn operator_call(mut a: i32, mut b: i32) -> Result<i32, Exc> {
        return Ok(((a) * (b)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_call_1(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *const S);
        return Ok((*this).v);
    }
    pub unsafe fn operator_call_2(this: LvalueRef<Const<Self>>, mut a: i32) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *const S);
        return Ok((((*this).v) + (a)));
    }
    pub unsafe fn operator_call_3(
        this: LvalueRef<Const<Self>>,
        mut a: i32,
        mut b: i32,
    ) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *const S);
        return Ok(((((*this).v) + (a)) + (b)));
    }
    pub unsafe fn operator_comma(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<S>>,
    ) -> Result<S, Exc> {
        let this = (this.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return Ok(S {
            v: ((((*this).v) * (10)) + ((*o).v)),
        });
    }
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *const S);
        return Ok((*this).v);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> Result<bool, Exc> {
        let this = (this.as_ptr() as *const S);
        return Ok((((*this).v) != (0)));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut s: S = S { v: 3 };
    let mut t: S = S { v: 4 };
    assert!(((S::operator_call_1(LvalueRef::bind(&raw const s),)?) == (3)));
    assert!(((S::operator_call_2(LvalueRef::bind(&raw const s), 1,)?) == (4)));
    assert!(((S::operator_call_3(LvalueRef::bind(&raw const s), 1, 2,)?) == (6)));
    assert!(
        (((S::operator_comma(LvalueRef::bind(&raw const s), LvalueRef::bind(&t),)?).v) == (34))
    );
    let mut i: i32 = S::to_i32(LvalueRef::bind(&raw const s))?;
    assert!(((i) == (3)));
    assert!((((S::to_i32(LvalueRef::bind(&raw const s),)?) + (1)) == (4)));
    if S::to_bool(LvalueRef::bind(&raw const s))? {
        assert!((S::to_bool(LvalueRef::bind(&raw const s),)?));
    } else {
        assert!((false));
    }
    let mut z: S = S { v: 0 };
    assert!((S::to_bool(LvalueRef::bind(&raw const s),)?));
    assert!((!(S::to_bool(LvalueRef::bind(&raw const z),)?)));
    assert!(
        ((S::to_bool(LvalueRef::bind(&raw const s),)?)
            && (!(S::to_bool(LvalueRef::bind(&raw const z),)?)))
    );
    let mut st: Static = <Static>::default();
    assert!(((Static::operator_call(6, 7,)?) == (42)));
    {
        temporary!(__tmp_0: S = ZeroInitialization::zero_init());
        assert!(
            ((S::operator_call_1(LvalueRef::bind(&(*(temporary!(__tmp_0 = S { v: 5 })))),)?)
                == (5))
        )
    };
    {
        temporary!(__tmp_1: S = ZeroInitialization::zero_init());
        assert!(
            ((S::operator_call_3(
                LvalueRef::bind(&(*(temporary!(__tmp_1 = S { v: 5 })))),
                1,
                1,
            )?) == (7))
        )
    };
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
