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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn nested_this(this: LvalueRef<Self>) -> Result<i32, Exc> {
        let this = this.as_pointer();
        let outer: Value<FnPtr<fn(i32) -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
            },
            |y: i32| -> Result<i32, Exc> {
                let y: Value<i32> = Rc::new(RefCell::new(y));
                let inner: Value<FnPtr<fn(i32) -> Result<i32, Exc>>> =
                    Rc::new(RefCell::new(lambda!(
                        {
                            let this_: Value<Ptr<S>> =
                                Rc::new(RefCell::new((*this_.borrow()).clone()));
                            let y: Value<i32> = Rc::new(RefCell::new((*y.borrow())));
                        },
                        |mut z: i32| -> Result<i32, Exc> {
                            return Ok((((*this_.borrow()).with(|__s| __s.v) + (*y.borrow())) + z));
                        }
                    )));
                return Ok(({ (*inner.borrow()).call(1)? }));
            }
        )));
        return Ok(({ (*outer.borrow()).call(20)? }));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let x: Value<i32> = Rc::new(RefCell::new(10));
    let outer: Value<FnPtr<fn(i32) -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
        {
            let x: Ptr<i32> = x.as_pointer();
        },
        |y: i32| -> Result<i32, Exc> {
            let y: Value<i32> = Rc::new(RefCell::new(y));
            let inner: Value<FnPtr<fn(i32) -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
                {
                    let x: Ptr<i32> = (x).clone();
                    let y: Value<i32> = Rc::new(RefCell::new((*y.borrow())));
                },
                |mut z: i32| -> Result<i32, Exc> {
                    return Ok((((x.read()) + (*y.borrow())) + z));
                }
            )));
            return Ok(({ (*inner.borrow()).call(1)? }));
        }
    )));
    assert!(({ (({ (*outer.borrow()).call(20,)? }) == 31) }));
    (*x.borrow_mut()) = 100;
    assert!(({ (({ (*outer.borrow()).call(20,)? }) == 121) }));
    let s: Value<S> = Rc::new(RefCell::new(S { v: 5 }));
    assert!((({ S::nested_this(LvalueRef::bind(s.as_pointer()),)? }) == 26));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
