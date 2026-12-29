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
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    pub step: i32,
}
impl S {
    pub fn add(this: LvalueRef<Self>, mut k: i32) -> Result<(), Exc> {
        let this = this.as_pointer();
        {
            field!(this, n).with_mut(|__v| *__v = *__v + k)
        };
        Ok(())
    }
    pub fn scaled(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = this.const_cast();
        return Ok((this.with(|__s| __s.n) * this.with(|__s| __s.step)));
    }
    pub fn bump(this: LvalueRef<Self>, mut by: i32) -> Result<(), Exc> {
        let this = this.as_pointer();
        let inc: Value<FnPtr<fn(i32) -> Result<(), Exc>>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
            },
            |mut k: i32| -> Result<(), Exc> {
                {
                    field!((*this_.borrow()), n).with_mut(|__v| *__v = *__v + k)
                };
                Ok(())
            }
        )));
        ({ (*inc.borrow()).call(by)? });
        ({ (*inc.borrow()).call(by)? });
        Ok(())
    }
    pub fn bump_via_method(this: LvalueRef<Self>, mut by: i32) -> Result<(), Exc> {
        let this = this.as_pointer();
        let inc: Value<FnPtr<fn(i32) -> Result<(), Exc>>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
            },
            |mut k: i32| -> Result<(), Exc> {
                ({ S::add(LvalueRef::bind({ (*this_.borrow()).clone() }), k)? });
                Ok(())
            }
        )));
        ({ (*inc.borrow()).call(by)? });
        Ok(())
    }
    pub fn read_scaled(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = this.const_cast();
        let get: Value<FnPtr<fn() -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
            },
            || -> Result<i32, Exc> {
                return Ok(({ S::scaled(LvalueRef::bind({ (*this_.borrow()).clone() }))? }));
            }
        )));
        return Ok(({ (*get.borrow()).call()? }).clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let s: Value<S> = Rc::new(RefCell::new(S { n: 0, step: 2 }));
    ({ S::bump(LvalueRef::bind(s.as_pointer()), 3)? });
    assert!(({ (*s.borrow()).n } == 6));
    ({ S::bump_via_method(LvalueRef::bind(s.as_pointer()), 4)? });
    assert!(({ (*s.borrow()).n } == 10));
    assert!((({ S::read_scaled(LvalueRef::bind(s.as_pointer()),)? }) == 20));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
