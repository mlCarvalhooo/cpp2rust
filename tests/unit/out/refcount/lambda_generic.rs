#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let twice: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {},
        |mut x: i32| -> Result<i32, Exc> {
            return Ok((x + x));
        },
        |mut x: f64| -> Result<f64, Exc> {
            return Ok((x + x));
        }
    )));
    assert!(
        ({
            (({
                (*twice.borrow())
                    .spec::<fn(i32) -> Result<i32, Exc>>(0)
                    .call(4)?
            }) == 8)
        })
    );
    assert!(
        ({
            (({
                (*twice.borrow())
                    .spec::<fn(f64) -> Result<f64, Exc>>(1)
                    .call(1.5_f64)?
            }) == 3_f64)
        })
    );
    let base: Value<i32> = Rc::new(RefCell::new(10));
    let add_base: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {
            let base: Value<i32> = Rc::new(RefCell::new((*base.borrow())));
        },
        |mut x: i32| -> Result<i32, Exc> {
            return Ok((x + (*base.borrow())));
        },
        |mut x: f64| -> Result<f64, Exc> {
            return Ok((x + ((*base.borrow()) as f64)));
        }
    )));
    assert!(
        ({
            (({
                (*add_base.borrow())
                    .spec::<fn(i32) -> Result<i32, Exc>>(0)
                    .call(5)?
            }) == 15)
        })
    );
    assert!(
        ({
            (({
                (*add_base.borrow())
                    .spec::<fn(f64) -> Result<f64, Exc>>(1)
                    .call(2.5_f64)?
            }) == 12.5_f64)
        })
    );
    let total: Value<i32> = Rc::new(RefCell::new(0));
    let accumulate: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {
            let total: Ptr<i32> = total.as_pointer();
        },
        |mut x: i32, mut y: i32| -> Result<(), Exc> {
            {
                total.with_mut(|__v| *__v = *__v + (x * y))
            };
            Ok(())
        },
        |mut x: u32, mut y: u32| -> Result<(), Exc> {
            total.write({ (((total.read()) as u32).wrapping_add((x).wrapping_mul(y))) as i32 });
            Ok(())
        }
    )));
    ({
        (*accumulate.borrow())
            .spec::<fn(i32, i32) -> Result<(), Exc>>(0)
            .call(2, 3)?
    });
    ({
        (*accumulate.borrow())
            .spec::<fn(u32, u32) -> Result<(), Exc>>(1)
            .call(4_u32, 5_u32)?
    });
    assert!(({ ((*total.borrow()) == 26) }));
    let sub: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {},
        |mut x: i32, mut y: i32| -> Result<i32, Exc> {
            return Ok((x - y));
        },
        |mut x: f64, mut y: f64| -> Result<f64, Exc> {
            return Ok((x - y));
        }
    )));
    assert!(
        ({
            (({
                (*sub.borrow())
                    .spec::<fn(i32, i32) -> Result<i32, Exc>>(0)
                    .call(9, 4)?
            }) == 5)
        })
    );
    assert!(
        ({
            (({
                (*sub.borrow())
                    .spec::<fn(f64, f64) -> Result<f64, Exc>>(1)
                    .call(2.5_f64, 1_f64)?
            }) == 1.5_f64)
        })
    );
    let mixed: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
        Generic,
        {
            let base: Value<i32> = Rc::new(RefCell::new((*base.borrow())));
        },
        |mut x: i32, mut y: i32| -> Result<i32, Exc> {
            return Ok(((x * y) + (*base.borrow())));
        },
        |mut x: i32, mut y: f64| -> Result<f64, Exc> {
            return Ok((((x as f64) * y) + ((*base.borrow()) as f64)));
        }
    )));
    assert!(
        ({
            (({
                (*mixed.borrow())
                    .spec::<fn(i32, i32) -> Result<i32, Exc>>(0)
                    .call(2, 3)?
            }) == 16)
        })
    );
    assert!(
        ({
            (({
                (*mixed.borrow())
                    .spec::<fn(i32, f64) -> Result<f64, Exc>>(1)
                    .call(2, 0.5_f64)?
            }) == 11_f64)
        })
    );
    let unused: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(Generic, {})));
    let outer: Value<FnPtr<fn(i32) -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
        {
            let base: Value<i32> = Rc::new(RefCell::new((*base.borrow())));
        },
        |mut y: i32| -> Result<i32, Exc> {
            let inner: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
                Generic,
                {},
                |mut z: i32| -> Result<i32, Exc> {
                    return Ok((z + 1));
                }
            )));
            return Ok((({
                (*inner.borrow())
                    .spec::<fn(i32) -> Result<i32, Exc>>(0)
                    .call(y)?
            }) + (*base.borrow())));
        }
    )));
    assert!(({ (({ (*outer.borrow()).call(5,)? }) == 16) }));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
