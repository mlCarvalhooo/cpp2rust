#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn inc_0(mut x: i32) -> Result<i32, Exc> {
    return Ok((x + 1));
}
pub fn dec_1(mut x: i32) -> Result<i32, Exc> {
    return Ok((x - 1));
}
pub fn pick_2(mut choose_inc: i32) -> Result<FnPtr<fn(i32) -> Result<i32, Exc>>, Exc> {
    if (choose_inc != 0) {
        return Ok(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(inc_0));
    }
    return Ok(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(dec_1));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let mut f: FnPtr<fn(i32) -> Result<i32, Exc>> = ({ pick_2(1)? });
    assert!((!((f).is_null())));
    assert!(({ (f).clone() } == { FnPtr::<fn(i32) -> Result<i32, Exc>>::new(inc_0) }));
    assert!((({ f.call(10,)? }) == 11));
    let mut g: FnPtr<fn(i32) -> Result<i32, Exc>> = ({ pick_2(0)? });
    assert!(({ (g).clone() } == { FnPtr::<fn(i32) -> Result<i32, Exc>>::new(dec_1) }));
    assert!((({ g.call(10,)? }) == 9));
    assert!(({ (f).clone() } != { (g).clone() }));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
