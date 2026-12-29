#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn square_0(mut x: i32) -> Result<i32, Exc> {
    return Ok((x * x));
}
pub fn negate_1(mut x: i32) -> Result<i32, Exc> {
    return Ok(-x);
}
pub fn add_2(mut a: i32, mut b: i32) -> Result<i32, Exc> {
    return Ok((a + b));
}
pub fn apply_unary_3(x: i32, __args: Box<[VaArg]>) -> Result<i32, Exc> {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let x: Value<i32> = Rc::new(RefCell::new(x));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>> =
        (*ap.borrow_mut()).arg::<FnPtr<fn(i32) -> Result<i32, Exc>>>();
    let mut result: i32 = ({ fn_.call({ (*x.borrow()) })? });
    return Ok(result);
}
pub fn apply_binary_4(mut a: i32, b: i32, __args: Box<[VaArg]>) -> Result<i32, Exc> {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let b: Value<i32> = Rc::new(RefCell::new(b));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut fn_: FnPtr<fn(i32, i32) -> Result<i32, Exc>> =
        (*ap.borrow_mut()).arg::<FnPtr<fn(i32, i32) -> Result<i32, Exc>>>();
    let mut result: i32 = ({ fn_.call(a, { (*b.borrow()) })? });
    return Ok(result);
}
pub fn not_supported_5(
    mut ctx: AnyPtr,
    mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>>,
    mut extra: AnyPtr,
) -> Result<i32, Exc> {
    return Ok(-3_i32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!(
        (({
            apply_unary_3(
                5,
                Box::new([(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(square_0)).into()]),
            )?
        }) == 25)
    );
    assert!(
        (({
            apply_unary_3(
                7,
                Box::new([(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(negate_1)).into()]),
            )?
        }) == -7_i32)
    );
    assert!(
        (({
            apply_binary_4(
                3,
                4,
                Box::new([(FnPtr::<fn(i32, i32) -> Result<i32, Exc>>::new(add_2)).into()]),
            )?
        }) == 7)
    );
    let dummy: Value<i32> = Rc::new(RefCell::new(0));
    assert!(
        (({
            not_supported_5(
                (dummy.as_pointer()).to_any(),
                FnPtr::<fn(i32) -> Result<i32, Exc>>::new(square_0),
                (dummy.as_pointer()).to_any(),
            )?
        }) == -3_i32)
    );
    let mut vu: FnPtr<fn(i32, Box<[VaArg]>) -> Result<i32, Exc>> =
        FnPtr::<fn(i32, Box<[VaArg]>) -> Result<i32, Exc>>::new(apply_unary_3);
    assert!(
        (({
            vu.call(
                6,
                Box::new([(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(square_0)).into()]),
            )?
        }) == 36)
    );
    let mut vb: FnPtr<fn(i32, i32, Box<[VaArg]>) -> Result<i32, Exc>> = FnPtr::<
        fn(i32, Box<[VaArg]>) -> Result<i32, Exc>,
    >::new(apply_unary_3)
    .cast::<fn(i32, i32, Box<[VaArg]>) -> Result<i32, Exc>>();
    vu = vb.cast::<fn(i32, Box<[VaArg]>) -> Result<i32, Exc>>();
    assert!(
        (({
            vu.call(
                2,
                Box::new([(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(negate_1)).into()]),
            )?
        }) == -2_i32)
    );
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
