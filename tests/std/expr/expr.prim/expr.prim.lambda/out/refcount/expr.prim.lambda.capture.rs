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
    let increment_twice: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {},
        |n: i32| -> Result<i32, Exc> {
            let n: Value<i32> = Rc::new(RefCell::new(n));
            let increment: Value<FnPtr<fn() -> Result<(), Exc>>> = Rc::new(RefCell::new(lambda!(
                {
                    let n: Ptr<i32> = n.as_pointer();
                },
                || -> Result<(), Exc> {
                    n.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    Ok(())
                }
            )));
            ({ (*increment.borrow()).call()? });
            ({ (*increment.borrow()).call()? });
            return Ok((*n.borrow()));
        }
    )));
    assert!(
        ({
            (({
                (*increment_twice.borrow())
                    .spec::<fn(i32) -> Result<i32, Exc>>(0)
                    .call(3)?
            }) == 5)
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
