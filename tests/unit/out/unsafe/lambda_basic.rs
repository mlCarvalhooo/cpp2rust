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
    let mut zero: FnPtr<fn() -> Result<i32, Exc>> =
        FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
            unsafe {
                return Ok(42);
            }
        });
    assert!(((zero.call()?) == (42)));
    let mut one: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
            unsafe {
                return Ok(((x) + (1)));
            }
        });
    assert!(((one.call(1,)?) == (2)));
    let mut three: FnPtr<fn(i32, i32, i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32, i32, i32) -> Result<i32, Exc>>::new(
            |mut x: i32, mut y: i32, mut z: i32| -> Result<i32, Exc> {
                unsafe {
                    return Ok(((((x) * (100)) + ((y) * (10))) + (z)));
                }
            },
        );
    assert!(((three.call(1, 2, 3,)?) == (123)));
    let k: i32 = 3;
    let m: i32 = 4;
    let mut constants: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
            unsafe {
                return Ok((((x) + (3)) + (4)));
            }
        });
    assert!(((constants.call(1,)?) == (8)));
    let n: i32 = ((k) + (m));
    let mut derived: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
            unsafe {
                return Ok(((x) + ((3) + (4))));
            }
        });
    assert!(((derived.call(1,)?) == (8)));
    let mut implicit: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
            unsafe {
                return Ok(((x) + (3)));
            }
        });
    assert!(((implicit.call(1,)?) == (4)));
    let mut bump: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
            unsafe {
                x += 1;
                return Ok(x);
            }
        });
    assert!(((bump.call(1,)?) == (2)));
    let mut through_ptr: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
            unsafe {
                let mut p: *mut i32 = (&mut x as *mut i32);
                (*p) = ((*p) * (2));
                return Ok(x);
            }
        });
    assert!(((through_ptr.call(4,)?) == (8)));
    let mut seed: i32 = 5;
    let mut boxed: i32 = through_ptr.call(seed)?;
    let mut boxed_ptr: *mut i32 = (&mut boxed as *mut i32);
    assert!(((*boxed_ptr) == (10)));
    assert!(((seed) == (5)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
