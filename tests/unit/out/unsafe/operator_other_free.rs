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
    pub v: i32,
}
pub unsafe fn operator_comma_0(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> Result<S, Exc> {
    let a = (a.as_ptr() as *const S);
    let b = (b.as_ptr() as *const S);
    return Ok(S {
        v: ((((*a).v) * (10)) + ((*b).v)),
    });
}
pub unsafe fn operator_literal__k_1(mut v: u64) -> Result<i64, Exc> {
    return Ok((((v).wrapping_mul(1000_u64)) as i64));
}
pub unsafe fn operator_literal__half_2(mut v: f64) -> Result<f64, Exc> {
    return Ok(((v) / (2_f64)));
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
    assert!(
        ((({
            let _a: *const S = &s;
            operator_comma_0(LvalueRef::bind(_a), LvalueRef::bind(&t))?
        })
        .v) == (34))
    );
    {
        temporary!(__tmp_0: S = ZeroInitialization::zero_init());
        assert!(
            ((({
                _ = temporary!(
                    __tmp_0 = ({
                        let _a: *const S = &s;
                        operator_comma_0(LvalueRef::bind(_a), LvalueRef::bind(&t))?
                    })
                );
                operator_comma_0(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&s))?
            })
            .v) == (343))
        )
    };
    assert!(((operator_literal__k_1(2_u64,)?) == (2000_i64)));
    assert!(((operator_literal__half_2(3_f64,)?) == (1.5_f64)));
    assert!(((operator_literal__k_1(4_u64,)?) == (4000_i64)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
