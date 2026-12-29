#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
const _: () = assert!(true, "Small<int>");
const _: () = assert!(
    (::std::mem::size_of::<i32>() == 4_usize),
    "sizeof(int) == 4"
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Sized {}
impl Sized {
    pub fn size(this: LvalueRef<Self>) -> Result<i32, Exc> {
        let this = this.as_pointer();
        return Ok(4);
    }
}
pub fn is_small_0() -> Result<bool, Exc> {
    return Ok(true);
}
pub fn is_small_1() -> Result<bool, Exc> {
    return Ok(false);
}
pub fn has_size_2() -> Result<bool, Exc> {
    return Ok(true);
}
pub fn has_size_3() -> Result<bool, Exc> {
    return Ok(false);
}
pub fn pick_4(mut x: i32) -> Result<i32, Exc> {
    {
        return Ok(1);
    }
    return Ok(2);
}
pub fn pick_5(mut x: i64) -> Result<i32, Exc> {
    {}
    return Ok(2);
}
pub fn pick_6(mut x: f32) -> Result<i32, Exc> {
    {}
    return Ok(2);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    const _: () = assert!(!(false), "!Small<long>");;
    assert!(({ is_small_0()? }));
    assert!((!({ is_small_1()? })));
    assert!((true));
    assert!((!(false)));
    assert!(({ has_size_2()? }));
    assert!((!({ has_size_3()? })));
    assert!((({ pick_4(1,)? }) == 1));
    assert!((({ pick_5(1_i64,)? }) == 2));
    assert!((({ pick_6(1_f32,)? }) == 2));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
