#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn int_cmp_0(mut v1: AnyPtr, mut v2: AnyPtr) -> Result<i32, Exc> {
    return Ok(({ (v1.reinterpret_cast::<i32>().read()) } - {
        (v2.reinterpret_cast::<i32>().read())
    }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let a1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let mut vptr1: AnyPtr = libcc2rs::c_bsearch(
        ((a1.decay().offset(0)).to_any()),
        ((a1.decay()).to_any()),
        (1_usize),
        (::std::mem::size_of::<i32>()),
        (FnPtr::<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>::new(int_cmp_0)),
    )?;
    assert!(({ (vptr1).clone() } == { (a1.decay().offset(0)).to_any() }));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
