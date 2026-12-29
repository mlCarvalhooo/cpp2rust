#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(a: LvalueRef<Const<i32>>) -> Result<LvalueRef<Const<i32>>, Exc> {
    let a = a.const_cast();
    return Ok(LvalueRef::bind((a).clone()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let mut pa: Ptr<i32> = (a.as_pointer());
    let b: Ptr<i32> = ({ foo_0(LvalueRef::bind((pa).clone()))? }).const_cast();
    assert!(((b.read()) == 1));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
