#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn array_ref_0(a: Ptr<u64>) -> Result<u64, Exc> {
    elem!(a, 0).write({ (elem!(a, 0).read()).wrapping_add(1_u64) });
    return Ok((elem!(a, (3_u64 as u64).wrapping_sub(1_u64)).read()));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct PtrCtor_unsigned_long_ {
    #[offset(0)]
    pub v: u64,
}
impl PtrCtor_unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<u64>) {
        field!(this, v).write((elem!(p, 1).read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct RefCtor_unsigned_long_ {
    #[offset(0)]
    pub v: u64,
}
impl RefCtor_unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>, x: LvalueRef<Const<u64>>) {
        let x = x.const_cast();
        field!(this, v).write((x.read()).wrapping_add(1_u64));
    }
}
pub fn neg_ll_1() -> Result<i64, Exc> {
    return Ok(-9000000_i64);
}
pub fn neg_char_2() -> Result<i8, Exc> {
    return Ok((b'\x80' as i8));
}
pub fn neg_int_3() -> Result<i32, Exc> {
    return Ok(-1);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let a1: Value<Box<[usize]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([1_usize, 2_usize, 3_usize])));
    assert!((({ array_ref_0((a1.decay()).reinterpret_cast::<u64>(),)? }) == 3_u64));
    assert!(({ ((*a1.borrow())[(0) as usize] == 2_usize) }));
    let a2: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([4_usize, 5_usize])));
    object!(
        pc,
        PtrCtor_unsigned_long_::constructor_1((a2.decay()).reinterpret_cast::<u64>())
    );
    assert!(({ (*pc.borrow()).v } == 5_u64));
    let v1: Value<usize> = Rc::new(RefCell::new(6_usize));
    object!(
        rc,
        RefCtor_unsigned_long_::constructor_1(LvalueRef::bind(
            (v1.as_pointer()).reinterpret_cast::<u64>()
        ))
    );
    assert!(({ (*rc.borrow()).v } == 7_u64));
    assert!((({ neg_ll_1()? }) == (-9000000_i32 as i64)));
    assert!(((({ neg_char_2()? }) as i32) == ((b'\x80' as i8) as i32)));
    assert!((({ neg_int_3()? }) == -1_i32));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
