#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn bump_0(mut arg: AnyPtr) -> Result<i32, Exc> {
    let mut value: Ptr<i32> = arg.reinterpret_cast::<i32>();
    {
        value.with_mut(|__v| *__v = *__v + 1)
    };
    return Ok((value.read()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let value: Value<i32> = Rc::new(RefCell::new(41));
    let mut opaque: AnyPtr = (value.as_pointer()).to_any();
    let mut typed: Ptr<i32> = opaque.reinterpret_cast::<i32>();
    assert!((({ bump_0((opaque).clone(),)? }) == 42));
    assert!(((typed.read()) == 42));
    typed.write(7);
    assert!(({ ((*value.borrow()) == 7) }));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
