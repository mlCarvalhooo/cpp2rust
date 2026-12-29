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
    let mut total: i32 = 4;
    let mut bump: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            let total: i32 = ((total) + (1));
        },
        || -> Result<i32, Exc> {
            return Ok((*total.prefix_inc()));
        }
    );
    assert!(((total) == (4)));
    assert!(((bump.call()?) == (6)));
    assert!(((bump.call()?) == (7)));
    assert!(((total) == (4)));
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
