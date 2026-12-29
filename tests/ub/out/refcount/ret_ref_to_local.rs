#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0() -> Result<LvalueRef<Const<i32>>, Exc> {
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return Ok(LvalueRef::bind::<Ptr<i32>>(temporary!(
            __tmp_0 = Rc::new(RefCell::new(5))
        )));
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let mut bar: i32 = (({ foo_0()? }).const_cast().read());
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
