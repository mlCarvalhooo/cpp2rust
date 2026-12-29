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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Handler {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub cb: FnPtr<fn(i32) -> Result<i32, Exc>>,
}
pub fn double_it_0(mut x: i32) -> Result<i32, Exc> {
    return Ok((x * 2));
}
pub fn negate_1(mut x: i32) -> Result<i32, Exc> {
    return Ok(-x);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct S {}
impl S {
    pub fn pick_1(mut x: i32) -> Result<i32, Exc> {
        return Ok((x + 1));
    }
    pub fn pick_2(mut x: i64) -> Result<i32, Exc> {
        return Ok(((x as i32) + 2));
    }
    pub fn solo(mut x: i32) -> Result<i32, Exc> {
        return Ok((x + 3));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub data_: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut data: i32) {
        field!(this, data_).write(data);
    }
    pub fn constructor_2(this: Ptr<Self>, x: RvalueRef<MoveOnly>) {
        let x = x.as_pointer();
        field!(this, data_).write(x.with(|__s| __s.data_));
        field!(x, data_).write(0);
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Result<i32, Exc> {
        let this = this.const_cast();
        return Ok(this.with(|__s| __s.data_));
    }
}
pub fn make_move_only_2(__return: Ptr<MoveOnly>) -> Result<(), Exc> {
    MoveOnly::constructor_1(__return.clone(), 4);
    return Ok(());
}
pub fn scale_move_only_3(__return: Ptr<MoveOnly>, x: ParameterObject<MoveOnly>) -> Result<(), Exc> {
    let x = x.as_pointer();
    MoveOnly::constructor_1(
        __return.clone(),
        (({ MoveOnly::get(LvalueRef::bind((x).clone()))? }) * 10),
    );
    return Ok(());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let mut p1: FnPtr<fn(i32) -> Result<i32, Exc>> =
        (FnPtr::<fn(i32) -> Result<i32, Exc>>::new(S::pick_1));
    let mut p2: FnPtr<fn(i32) -> Result<i32, Exc>> =
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(S::solo);
    assert!((({ p1.call(5,)? }) == 6));
    assert!((({ p2.call(5,)? }) == 8));
    assert!((({ S::pick_2(5_i64,)? }) == 7));
    let mut h3: Handler = Handler {
        tag: 3,
        cb: (FnPtr::<fn(i32) -> Result<i32, Exc>>::new(S::pick_1)),
    };
    assert!((({ h3.cb.call(1,)? }) == 2));
    let mut h1: Handler = Handler {
        tag: 1,
        cb: FnPtr::<fn(i32) -> Result<i32, Exc>>::new(double_it_0),
    };
    let mut h2: Handler = Handler {
        tag: 2,
        cb: FnPtr::<fn(i32) -> Result<i32, Exc>>::new(negate_1),
    };
    assert!((!((h1.cb).is_null())));
    assert!((({ h1.cb.call(5,)? }) == 10));
    assert!((({ h2.cb.call(7,)? }) == -7_i32));
    h1.cb = FnPtr::<fn(i32) -> Result<i32, Exc>>::new(negate_1);
    assert!((({ h1.cb.call(3,)? }) == -3_i32));
    assert!(({ (h1.cb).clone() } == { (h2.cb).clone() }));
    let mut mk: FnPtr<fn(Ptr<MoveOnly>) -> Result<(), Exc>> =
        FnPtr::<fn(Ptr<MoveOnly>) -> Result<(), Exc>>::new(make_move_only_2);
    object!(m, (MoveOnly), |m| ({ mk.call(m.clone(),)? }));
    assert!((({ MoveOnly::get(LvalueRef::bind(m.as_pointer()),)? }) == 4));
    let mut sc: FnPtr<fn(Ptr<MoveOnly>, ParameterObject<MoveOnly>) -> Result<(), Exc>> =
        FnPtr::<fn(Ptr<MoveOnly>, ParameterObject<MoveOnly>) -> Result<(), Exc>>::new(
            scale_move_only_3,
        );
    object!(n, (MoveOnly), |n| {
        temporary!(__tmp_0: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            _ = temporary!(
                __tmp_0,
                MoveOnly::constructor_2(__tmp_0.as_pointer(), RvalueRef::bind(m.as_pointer()))
            );
            sc.call(n.clone(), ParameterObject::bind(__tmp_0.as_pointer()))?
        })
    });
    assert!((({ MoveOnly::get(LvalueRef::bind(n.as_pointer()),)? }) == 40));
    assert!((({ MoveOnly::get(LvalueRef::bind(m.as_pointer()),)? }) == 0));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
