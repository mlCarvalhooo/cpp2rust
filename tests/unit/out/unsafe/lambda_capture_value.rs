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
    pub x: i32,
    pub y: i32,
}
pub unsafe fn read_0(v: LvalueRef<Const<i32>>) -> Result<i32, Exc> {
    let v = (v.as_ptr() as *const i32);
    return Ok((*v));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut factor: i32 = 3;
    let mut scale: FnPtr<fn(i32) -> Result<i32, Exc>> = lambda!(
        {
            let factor: i32 = factor;
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) * (factor)));
        }
    );
    assert!(((scale.call(4,)?) == (12)));
    factor = 100;
    assert!(((scale.call(4,)?) == (12)));
    let mut slot: i32 = 7;
    let mut p: *mut i32 = (&mut slot as *mut i32);
    let mut read_ptr: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            let p: *mut i32 = p;
        },
        || -> Result<i32, Exc> {
            return Ok((*p));
        }
    );
    slot = 8;
    assert!(((read_ptr.call()?) == (8)));
    let mut s: S = S { x: 1, y: 2 };
    let mut sum: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            let s: S = s;
        },
        || -> Result<i32, Exc> {
            return Ok(((s.x) + (s.y)));
        }
    );
    s.x = 50;
    assert!(((sum.call()?) == (3)));
    let mut base: i32 = 10;
    let mut shifted: FnPtr<fn(i32) -> Result<i32, Exc>> = lambda!(
        {
            let y: i32 = ((base) + (1));
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) + (y)));
        }
    );
    assert!(((shifted.call(5,)?) == (16)));
    let k: i32 = 3;
    let mut by_copy: FnPtr<fn(i32) -> Result<i32, Exc>> = lambda!(
        {
            let k: i32 = k;
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) + (3)));
        }
    );
    assert!(((by_copy.call(1,)?) == (4)));
    let mut by_copy_used: FnPtr<fn(i32) -> Result<i32, Exc>> = lambda!(
        {
            let k: i32 = k;
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) + (read_0(LvalueRef::bind(&k))?)));
        }
    );
    assert!(((by_copy_used.call(1,)?) == (4)));
    let mut implicit_used: FnPtr<fn(i32) -> Result<i32, Exc>> = lambda!(
        {
            let k: i32 = k;
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) + (read_0(LvalueRef::bind(&k))?)));
        }
    );
    assert!(((implicit_used.call(1,)?) == (4)));
    let mut by_ref: FnPtr<fn(i32) -> Result<i32, Exc>> = lambda!(
        {
            let k: *const i32 = &k;
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) + (3)));
        }
    );
    assert!(((by_ref.call(1,)?) == (4)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
