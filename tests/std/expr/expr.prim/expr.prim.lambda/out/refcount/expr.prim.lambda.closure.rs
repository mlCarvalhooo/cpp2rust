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
    let twice: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {},
        |mut x: i32| -> Result<i32, Exc> {
            return Ok((x * 2));
        }
    )));
    let mut n: i32 = 4;
    assert!((n == 4));
    assert!(
        ({
            (({
                (*twice.borrow())
                    .spec::<fn(i32) -> Result<i32, Exc>>(0)
                    .call(3)?
            }) == 6)
        })
    );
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
