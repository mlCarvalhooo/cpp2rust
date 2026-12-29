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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut twice: FnPtr<Generic> = lambda!(
        Generic,
        {},
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) + (x)));
        },
        |mut x: f64| -> Result<f64, Exc> {
            return Ok(((x) + (x)));
        }
    );
    assert!(((twice.spec::<fn(i32) -> Result<i32, Exc>>(0).call(4,)?) == (8)));
    assert!(
        ((twice
            .spec::<fn(f64) -> Result<f64, Exc>>(1)
            .call(1.5_f64,)?)
            == (3_f64))
    );
    let mut base: i32 = 10;
    let mut add_base: FnPtr<Generic> = lambda!(
        Generic,
        {
            let base: i32 = base;
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) + (base)));
        },
        |mut x: f64| -> Result<f64, Exc> {
            return Ok(((x) + (base as f64)));
        }
    );
    assert!(((add_base.spec::<fn(i32) -> Result<i32, Exc>>(0).call(5,)?) == (15)));
    assert!(
        ((add_base
            .spec::<fn(f64) -> Result<f64, Exc>>(1)
            .call(2.5_f64,)?)
            == (12.5_f64))
    );
    let mut total: i32 = 0;
    let mut accumulate: FnPtr<Generic> = lambda!(
        Generic,
        {
            let total: *mut i32 = &mut total;
        },
        |mut x: i32, mut y: i32| -> Result<(), Exc> {
            (*total) += ((x) * (y));
            Ok(())
        },
        |mut x: u32, mut y: u32| -> Result<(), Exc> {
            (*total) = (((*total) as u32).wrapping_add((x).wrapping_mul(y))) as i32;
            Ok(())
        }
    );
    accumulate
        .spec::<fn(i32, i32) -> Result<(), Exc>>(0)
        .call(2, 3)?;
    accumulate
        .spec::<fn(u32, u32) -> Result<(), Exc>>(1)
        .call(4_u32, 5_u32)?;
    assert!(((total) == (26)));
    let mut sub: FnPtr<Generic> = lambda!(
        Generic,
        {},
        |mut x: i32, mut y: i32| -> Result<i32, Exc> {
            return Ok(((x) - (y)));
        },
        |mut x: f64, mut y: f64| -> Result<f64, Exc> {
            return Ok(((x) - (y)));
        }
    );
    assert!(
        ((sub
            .spec::<fn(i32, i32) -> Result<i32, Exc>>(0)
            .call(9, 4,)?)
            == (5))
    );
    assert!(
        ((sub
            .spec::<fn(f64, f64) -> Result<f64, Exc>>(1)
            .call(2.5_f64, 1_f64,)?)
            == (1.5_f64))
    );
    let mut mixed: FnPtr<Generic> = lambda!(
        Generic,
        {
            let base: i32 = base;
        },
        |mut x: i32, mut y: i32| -> Result<i32, Exc> {
            return Ok((((x) * (y)) + (base)));
        },
        |mut x: i32, mut y: f64| -> Result<f64, Exc> {
            return Ok((((x as f64) * (y)) + (base as f64)));
        }
    );
    assert!(
        ((mixed
            .spec::<fn(i32, i32) -> Result<i32, Exc>>(0)
            .call(2, 3,)?)
            == (16))
    );
    assert!(
        ((mixed
            .spec::<fn(i32, f64) -> Result<f64, Exc>>(1)
            .call(2, 0.5_f64,)?)
            == (11_f64))
    );
    let mut unused: FnPtr<Generic> = lambda!(Generic, {});
    let mut outer: FnPtr<fn(i32) -> Result<i32, Exc>> = lambda!(
        {
            let base: i32 = base;
        },
        |mut y: i32| -> Result<i32, Exc> {
            let mut inner: FnPtr<Generic> =
                lambda!(Generic, {}, |mut z: i32| -> Result<i32, Exc> {
                    return Ok(((z) + (1)));
                });
            return Ok(((inner.spec::<fn(i32) -> Result<i32, Exc>>(0).call(y)?) + (base)));
        }
    );
    assert!(((outer.call(5,)?) == (16)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
