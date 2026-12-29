#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fatorial_0(mut n: i32) -> Result<i32, Exc> {
    if (n == 0) {
        return Ok(1);
    }
    return Ok((n * ({ fatorial_0((n - 1))? })));
}
pub fn fatorial_by_ref_1(n: LvalueRef<i32>) -> Result<(), Exc> {
    let n = n.as_pointer();
    if ((n.read()) == 1) {
        {
            n.with_mut(|__v| *__v = *__v * 1)
        };
        return Ok(());
    }
    let n_1: Value<i32> = Rc::new(RefCell::new(((n.read()) - 1)));
    ({ fatorial_by_ref_1(LvalueRef::bind(n_1.as_pointer()))? });
    {
        let __rhs = { (*n_1.borrow()) };
        n.with_mut(|__v| *__v = *__v * __rhs)
    };
    Ok(())
}
pub fn fatorial_by_ptr_2(mut n: Ptr<i32>) -> Result<(), Exc> {
    if ((n.read()) == 1) {
        {
            n.with_mut(|__v| *__v = *__v * 1)
        };
        return Ok(());
    }
    let n_1: Value<i32> = Rc::new(RefCell::new(((n.read()) - 1)));
    ({ fatorial_by_ptr_2((n_1.as_pointer()))? });
    {
        let __rhs = { (*n_1.borrow()) };
        n.with_mut(|__v| *__v = *__v * __rhs)
    };
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let n1: Value<i32> = Rc::new(RefCell::new(2));
    ({ fatorial_by_ptr_2((n1.as_pointer()))? });
    let n: Value<i32> = Rc::new(RefCell::new(((*n1.borrow()) + 1)));
    ({ fatorial_by_ref_1(LvalueRef::bind(n.as_pointer()))? });
    assert!((({ fatorial_0({ (*n.borrow()) },)? }) == 720));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
