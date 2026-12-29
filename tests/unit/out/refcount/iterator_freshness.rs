#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(a0: ParameterObject<RandomAccessIterator<i32>>) -> Result<(), Exc> {
    let a0 = a0.as_pointer();
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    object!(mut vec_, (CxxVector<i32>), |vec_| CxxVector::construct(
        (vec_),
        ((4_usize),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((vec_).begin()));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            _ = temporary!(
                __tmp_0,
                Constructor::construct(
                    (__tmp_0.as_pointer()),
                    ((it.as_pointer()).bind_lvalue_const(),)
                )
            );
            foo_0(ParameterObject::bind(__tmp_0.as_pointer()))?
        })
    };
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
