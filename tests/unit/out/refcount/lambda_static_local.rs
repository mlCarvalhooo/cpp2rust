#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static a_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let next: Value<FnPtr<fn() -> Result<i32, Exc>>> =
        Rc::new(RefCell::new(FnPtr::<fn() -> Result<i32, Exc>>::new(
            || -> Result<i32, Exc> {
                {
                    return Ok((*(*n_1.with(Value::clone).borrow_mut()).prefix_inc()));
                }
            },
        )));
    assert!(({ (({ (*next.borrow()).call()? }) == 1) }));
    assert!(({ (({ (*next.borrow()).call()? }) == 2) }));
    let copy: Value<FnPtr<fn() -> Result<i32, Exc>>> =
        Rc::new(RefCell::new((*next.borrow()).copy_from()));
    assert!(({ (({ (*copy.borrow()).call()? }) == 3) }));
    assert!(({ (({ (*next.borrow()).call()? }) == 4) }));
    let fresh: Value<FnPtr<fn() -> Result<i32, Exc>>> =
        Rc::new(RefCell::new(FnPtr::<fn() -> Result<i32, Exc>>::new(
            || -> Result<i32, Exc> {
                {
                    return Ok((*(*n_1.with(Value::clone).borrow_mut()).prefix_inc()));
                }
            },
        )));
    assert!(({ (({ (*fresh.borrow()).call()? }) == 5) }));
    assert!(({ (({ (*next.borrow()).call()? }) == 6) }));
    let per_type: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {},
        |mut x: i32| -> Result<i32, Exc> {
            (*calls_2.with(Value::clone).borrow_mut()).postfix_inc();
            return Ok(calls_2.with(|rc| *rc.borrow()));
        },
        |mut x: f64| -> Result<i32, Exc> {
            (*calls_3.with(Value::clone).borrow_mut()).postfix_inc();
            return Ok(calls_3.with(|rc| *rc.borrow()));
        }
    )));
    assert!(
        ({
            (({
                (*per_type.borrow())
                    .spec::<fn(i32) -> Result<i32, Exc>>(0)
                    .call(1)?
            }) == 1)
        })
    );
    assert!(
        ({
            (({
                (*per_type.borrow())
                    .spec::<fn(i32) -> Result<i32, Exc>>(0)
                    .call(2)?
            }) == 2)
        })
    );
    assert!(
        ({
            (({
                (*per_type.borrow())
                    .spec::<fn(f64) -> Result<i32, Exc>>(1)
                    .call(1_f64)?
            }) == 1)
        })
    );
    assert!(
        ({
            (({
                (*per_type.borrow())
                    .spec::<fn(i32) -> Result<i32, Exc>>(0)
                    .call(3)?
            }) == 3)
        })
    );
    let read: Value<FnPtr<fn(i32) -> Result<i32, Exc>>> =
        Rc::new(RefCell::new(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(
            |mut _a0: i32| -> Result<i32, Exc> {
                {
                    return Ok(a_0.with(|rc| *rc.borrow()));
                }
            },
        )));
    assert!(({ (({ (*read.borrow()).call(0,)? }) == 0) }));
    a_0.with(|rc| *rc.borrow_mut() = 1);
    assert!(({ (({ (*read.borrow()).call(0,)? }) == 1) }));
    let local: Value<FnPtr<fn() -> Result<i32, Exc>>> =
        Rc::new(RefCell::new(FnPtr::<fn() -> Result<i32, Exc>>::new(
            || -> Result<i32, Exc> {
                {
                    let mut p: P_4 = P_4 { x: 2, y: 3 };
                    return Ok((p.x * p.y));
                }
            },
        )));
    assert!(({ (({ (*local.borrow()).call()? }) == 6) }));
    return Ok(0);
}
thread_local!(
    static n_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    static calls_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    static calls_3: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P_4 {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn __cpp2rust_init_globals() {
    let _ = a_0.with(|_| ());
}
