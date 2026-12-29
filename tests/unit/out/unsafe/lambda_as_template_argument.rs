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
pub unsafe fn apply_int_0(
    mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>>,
    mut x: i32,
) -> Result<i32, Exc> {
    return Ok(fn_.call(x)?);
}
pub unsafe fn apply_int_1(mut fn_: FnPtr<Generic>, mut x: i32) -> Result<i32, Exc> {
    return Ok(fn_.spec::<fn(i32) -> Result<i32, Exc>>(0).call(x)?);
}
pub unsafe fn apply_int_2(mut fn_: FnPtr<Generic>, mut x: i32) -> Result<i32, Exc> {
    return Ok(fn_.spec::<fn(i32) -> Result<i32, Exc>>(0).call(x)?);
}
pub unsafe fn apply_int_3(mut fn_: FnPtr<Generic>, mut x: i32) -> Result<i32, Exc> {
    return Ok(fn_.spec::<fn(i32) -> Result<i32, Exc>>(0).call(x)?);
}
pub unsafe fn apply_double_4(mut fn_: FnPtr<Generic>, mut x: f64) -> Result<f64, Exc> {
    return Ok(fn_.spec::<fn(f64) -> Result<f64, Exc>>(1).call(x)?);
}
pub unsafe fn apply_double_5(mut fn_: FnPtr<Generic>, mut x: f64) -> Result<f64, Exc> {
    return Ok(fn_.spec::<fn(f64) -> Result<f64, Exc>>(1).call(x)?);
}
pub unsafe fn apply_twice_6(
    mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>>,
    mut x: i32,
) -> Result<i32, Exc> {
    return Ok(({
        let _x: i32 = fn_.call(x)?;
        fn_.call(_x)?
    }));
}
pub unsafe fn none_match_7(
    mut pred: FnPtr<fn(i32) -> Result<bool, Exc>>,
    mut a: i32,
    mut b: i32,
) -> Result<bool, Exc> {
    let mut neg_pred: FnPtr<fn(i32) -> Result<bool, Exc>> = lambda!(
        {
            let pred: *mut FnPtr<fn(i32) -> Result<bool, Exc>> = &mut pred;
        },
        |mut x: i32| -> Result<bool, Exc> {
            return Ok(!((*pred).call(x)?));
        }
    );
    return Ok((neg_pred.call(a)?) && (neg_pred.call(b)?));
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
    assert!(((apply_twice_6(scale.copy_from(), 4,)?) == (36)));
    assert!(
        ((apply_int_0(
            FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
                unsafe {
                    return Ok(-x);
                }
            }),
            9,
        )?) == (-9_i32))
    );
    let mut generic_scale: FnPtr<Generic> = lambda!(
        Generic,
        {
            let factor: i32 = factor;
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) * (factor)));
        },
        |mut x: f64| -> Result<f64, Exc> {
            return Ok(((x) * (factor as f64)));
        }
    );
    assert!(((apply_int_1(generic_scale.copy_from(), 4,)?) == (12)));
    assert!(((apply_double_4(generic_scale.copy_from(), 1.5_f64,)?) == (4.5_f64)));
    assert!(
        ((apply_int_2(
            lambda!(Generic, {}, |mut x: i32| -> Result<i32, Exc> {
                return Ok(-x);
            }),
            9,
        )?) == (-9_i32))
    );
    let mut offset: FnPtr<Generic> = lambda!(
        Generic,
        {
            let factor: i32 = factor;
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok(((x) + (factor)));
        },
        |mut x: f64| -> Result<f64, Exc> {
            return Ok(((x) + (factor as f64)));
        }
    );
    assert!(((apply_int_3(offset.copy_from(), 4,)?) == (7)));
    assert!(((apply_double_5(offset.copy_from(), 1.5_f64,)?) == (4.5_f64)));
    let mut is_even: FnPtr<fn(i32) -> Result<bool, Exc>> =
        FnPtr::<fn(i32) -> Result<bool, Exc>>::new(|mut x: i32| -> Result<bool, Exc> {
            unsafe {
                return Ok((((x) % (2)) == (0)));
            }
        });
    assert!((none_match_7(is_even.copy_from(), 1, 3,)?));
    assert!((!(none_match_7(is_even.copy_from(), 1, 4,)?)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
