#![deny(unused_must_use)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut fact: FnPtr<Generic> = lambda!(Generic, {}, |mut self_: FnPtr<Generic>,
                                                         mut n: i32|
     -> Result<i32, Exc> {
        if ((n) <= (1)) {
            return Ok(1);
        }
        return Ok(((n)
            * ({
                let _self_: FnPtr<Generic> = self_.copy_from();
                self_
                    .spec::<fn(FnPtr<Generic>, i32) -> Result<i32, Exc>>(0)
                    .call(_self_, ((n) - (1)))?
            })));
    });
    assert!(
        (({
            let _self_: FnPtr<Generic> = fact.copy_from();
            fact.spec::<fn(FnPtr<Generic>, i32) -> Result<i32, Exc>>(0)
                .call(_self_, 5)?
        }) == (120))
    );
    let mut calls: i32 = 0;
    let mut fib: FnPtr<Generic> = lambda!(
        Generic,
        {
            let calls: *mut i32 = &mut calls;
        },
        |self_: LvalueRef<FnPtr<Generic>>, mut n: i32| -> Result<i32, Exc> {
            let self_ = (self_.as_ptr() as *mut FnPtr<Generic>);
            (*calls).postfix_inc();
            if ((n) <= (2)) {
                return Ok(1);
            }
            return Ok((({
                let _self_: *mut FnPtr<Generic> = self_;
                (*self_)
                    .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> Result<i32, Exc>>(0)
                    .call(LvalueRef::bind(_self_), ((n) - (1)))?
            }) + ({
                let _self_: *mut FnPtr<Generic> = self_;
                (*self_)
                    .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> Result<i32, Exc>>(0)
                    .call(LvalueRef::bind(_self_), ((n) - (2)))?
            })));
        }
    );
    assert!(
        (({
            let _self_: *mut FnPtr<Generic> = &mut fib;
            fib.spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> Result<i32, Exc>>(0)
                .call(LvalueRef::bind(_self_), 6)?
        }) == (8))
    );
    assert!(((calls) == (15)));
    let mut depth: i32 = 0;
    let mut count_down: FnPtr<Generic> = lambda!(
        Generic,
        {
            let depth: *mut i32 = &mut depth;
        },
        |self_: LvalueRef<Const<FnPtr<Generic>>>, mut n: i32| -> Result<(), Exc> {
            let self_ = (self_.as_ptr() as *const FnPtr<Generic>);
            if ((n) == (0)) {
                return Ok(());
            }
            (*depth).postfix_inc();
            ({
                let _self_: *const FnPtr<Generic> = self_;
                (*self_)
                    .spec::<fn(LvalueRef<Const<FnPtr<Generic>>>, i32) -> Result<(), Exc>>(0)
                    .call(LvalueRef::bind(_self_), ((n) - (1)))?
            });
            Ok(())
        }
    );
    ({
        let _self_: *const FnPtr<Generic> = &count_down;
        count_down
            .spec::<fn(LvalueRef<Const<FnPtr<Generic>>>, i32) -> Result<(), Exc>>(0)
            .call(LvalueRef::bind(_self_), 4)?
    });
    assert!(((depth) == (4)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
