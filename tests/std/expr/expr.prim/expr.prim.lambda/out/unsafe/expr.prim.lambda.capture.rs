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
pub unsafe fn test_0() -> Result<(), Exc> {
    let mut increment_twice: FnPtr<Generic> =
        lambda!(Generic, {}, |mut n: i32| -> Result<i32, Exc> {
            let mut increment: FnPtr<fn() -> Result<(), Exc>> = lambda!(
                {
                    let n: *mut i32 = &mut n;
                },
                || -> Result<(), Exc> {
                    (*n).prefix_inc();
                    Ok(())
                }
            );
            increment.call()?;
            increment.call()?;
            return Ok(n);
        });
    assert!(
        ((increment_twice
            .spec::<fn(i32) -> Result<i32, Exc>>(0)
            .call(3,)?)
            == (5))
    );
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    test_0()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
