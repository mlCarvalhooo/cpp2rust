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
    pub n: i32,
}
impl S {
    pub fn twice(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = this.const_cast();
        return Ok((this.with(|__s| __s.n) * 2));
    }
    pub fn modify_copy(this: LvalueRef<Self>) -> Result<i32, Exc> {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn() -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<S> = Rc::new(RefCell::new((*this.upgrade().deref())));
            },
            || -> Result<i32, Exc> {
                {
                    field!(this_.as_pointer(), n).with_mut(|__v| *__v = *__v + 10)
                };
                return Ok(this_.as_pointer().with(|__s| __s.n));
            }
        )));
        let mut r: i32 = ({ (*f.borrow()).call()? }).clone();
        return Ok(((r * 100) + this.with(|__s| __s.n)));
    }
    pub fn snapshot(this: LvalueRef<Self>) -> Result<i32, Exc> {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn() -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<S> = Rc::new(RefCell::new((*this.upgrade().deref())));
            },
            || -> Result<i32, Exc> {
                return Ok(({ S::twice(LvalueRef::bind(this_.as_pointer()))? }));
            }
        )));
        field!(this, n).write(99);
        return Ok(({ (*f.borrow()).call()? }).clone());
    }
    pub fn mixed(this: LvalueRef<Self>, k: i32) -> Result<i32, Exc> {
        let this = this.as_pointer();
        let k: Value<i32> = Rc::new(RefCell::new(k));
        let f: Value<FnPtr<fn() -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<S> = Rc::new(RefCell::new((*this.upgrade().deref())));
                let k: Value<i32> = Rc::new(RefCell::new((*k.borrow())));
            },
            || -> Result<i32, Exc> {
                return Ok((this_.as_pointer().with(|__s| __s.n) + (*k.borrow())));
            }
        )));
        field!(this, n).write(0);
        return Ok(({ (*f.borrow()).call()? }).clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let s: Value<S> = Rc::new(RefCell::new(S { n: 1 }));
    assert!((({ S::modify_copy(LvalueRef::bind(s.as_pointer()),)? }) == 1101));
    assert!(({ (*s.borrow()).n } == 1));
    assert!((({ S::snapshot(LvalueRef::bind(s.as_pointer()),)? }) == 2));
    assert!(({ (*s.borrow()).n } == 99));
    assert!((({ S::mixed(LvalueRef::bind(s.as_pointer()), 1,)? }) == 100));
    assert!(({ (*s.borrow()).n } == 0));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
