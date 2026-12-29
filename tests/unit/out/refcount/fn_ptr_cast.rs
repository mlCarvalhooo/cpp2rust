#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn double_it_0(mut x: i32) -> Result<i32, Exc> {
    return Ok((x * 2));
}
pub fn test_roundtrip_1() -> Result<(), Exc> {
    let mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(double_it_0);
    assert!((({ fn_.call(5,)? }) == 10));
    let mut gfn: FnPtr<fn() -> Result<(), Exc>> = fn_.cast::<fn() -> Result<(), Exc>>();
    assert!((!((gfn).is_null())));
    let mut fn2: FnPtr<fn(i32) -> Result<i32, Exc>> = gfn.cast::<fn(i32) -> Result<i32, Exc>>();
    assert!((({ fn2.call(5,)? }) == 10));
    assert!(({ (fn2).clone() } == { (fn_).clone() }));
    Ok(())
}
pub fn test_double_cast_2() -> Result<(), Exc> {
    let mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(double_it_0);
    let mut fn2: FnPtr<fn(i32) -> Result<i32, Exc>> = fn_
        .cast::<fn() -> Result<(), Exc>>()
        .cast::<fn(i32) -> Result<i32, Exc>>();
    assert!((({ fn2.call(5,)? }) == 10));
    assert!(({ (fn2).clone() } == { (fn_).clone() }));
    Ok(())
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Command {
    #[offset(0)]
    #[byte_size(8)]
    pub data: AnyPtr,
}
pub fn test_void_ptr_to_fn_3() -> Result<(), Exc> {
    let mut cmd: Command = <Command>::default();
    cmd.data = FnPtr::<fn(i32) -> Result<i32, Exc>>::new(double_it_0).to_any();
    let mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>> = cmd
        .data
        .cast_fn::<fn(i32) -> Result<i32, Exc>>()
        .expect("ub:wrong fn type");
    assert!((({ fn_.call(5,)? }) == 10));
    Ok(())
}
pub fn add_offset_4(mut base: Ptr<i32>, mut offset: i32) -> Result<i32, Exc> {
    return Ok(({ (base.read()) } + { offset }));
}
pub fn test_call_through_cast_5() -> Result<(), Exc> {
    let mut gfn: FnPtr<fn(AnyPtr, i32) -> Result<i32, Exc>> = FnPtr::<
        fn(Ptr<i32>, i32) -> Result<i32, Exc>,
    >::new(add_offset_4)
    .cast::<fn(AnyPtr, i32) -> Result<i32, Exc>>();
    let val: Value<i32> = Rc::new(RefCell::new(100));
    let mut result: i32 = ({ gfn.call((val.as_pointer()).to_any(), 42)? });
    assert!((result == 142));
    Ok(())
}
pub fn test_null_cast_6() -> Result<(), Exc> {
    let mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>> = FnPtr::<fn(i32) -> Result<i32, Exc>>::null();
    let mut gfn: FnPtr<fn() -> Result<(), Exc>> = fn_.cast::<fn() -> Result<(), Exc>>();
    assert!(((gfn).is_null()));
    assert!(((gfn.cast::<fn(i32) -> Result<i32, Exc>>()).is_null()));
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ test_roundtrip_1()? });
    ({ test_double_cast_2()? });
    ({ test_void_ptr_to_fn_3()? });
    ({ test_call_through_cast_5()? });
    ({ test_null_cast_6()? });
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
