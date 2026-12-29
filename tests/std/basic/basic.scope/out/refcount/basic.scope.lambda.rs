#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() -> Result<(), Exc> {
    let mut total: i32 = 4;
    let bump: Value<FnPtr<fn() -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
        {
            let total: Value<i32> = Rc::new(RefCell::new((total + 1)));
        },
        || -> Result<i32, Exc> {
            return Ok((*(*total.borrow_mut()).prefix_inc()));
        }
    )));
    assert!((total == 4));
    assert!(({ (({ (*bump.borrow()).call()? }) == 6) }));
    assert!(({ (({ (*bump.borrow()).call()? }) == 7) }));
    assert!((total == 4));
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ test_0()? });
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
