#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct S_int_ {
    #[offset(0)]
    pub x: i32,
}
impl S_int_ {
    pub fn set(this: LvalueRef<Self>, mut v: i32) -> Result<(), Exc> {
        let this = this.as_pointer();
        field!(this, x).write(v);
        Ok(())
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S_int_ {
    fn default() -> Self {
        { S_int_ { x: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let p: Value<S_int_> = Rc::new(RefCell::new(<S_int_>::default()));
    ({ S_int_::set(LvalueRef::bind(p.as_pointer()), 3)? });
    assert!((({ f_0((p.as_pointer()),)? }) == 3));
    return Ok(0);
}
impl S_int_ {
    pub fn get(this: LvalueRef<Self>) -> Result<i32, Exc> {
        let this = this.as_pointer();
        return Ok(this.with(|__s| __s.x));
    }
}
pub fn f_0(mut p: Ptr<S_int_>) -> Result<i32, Exc> {
    return Ok(({ S_int_::get(LvalueRef::bind(p))? }));
}
pub fn __cpp2rust_init_globals() {}
