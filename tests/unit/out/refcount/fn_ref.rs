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
pub fn twice_1(mut x: i32) -> Result<i32, Exc> {
    return Ok((2 * x));
}
pub fn call_ref_2(f: FnPtr<fn(i32) -> Result<i32, Exc>>, mut x: i32) -> Result<i32, Exc> {
    return Ok(({ f.call(x)? }));
}
pub fn call_deduced_3(f: FnPtr<fn(i32) -> Result<i32, Exc>>, mut x: i32) -> Result<i32, Exc> {
    return Ok(({ f.call(x)? }));
}
pub fn call_forwarded_4(f: FnPtr<fn(i32) -> Result<i32, Exc>>, mut x: i32) -> Result<i32, Exc> {
    return Ok(({ f.call(x)? }));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub f: FnPtr<fn(i32) -> Result<i32, Exc>>,
}
impl Holder {
    pub fn run(this: LvalueRef<Const<Self>>, mut x: i32) -> Result<i32, Exc> {
        let this = this.const_cast();
        return Ok(({ this.with(|__s| __s.f.clone()).call(x)? }));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ call_ref_2(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(square_0), 3,)? }) == 9));
    assert!((({ call_ref_2(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(twice_1), 3,)? }) == 6));
    let r: FnPtr<fn(i32) -> Result<i32, Exc>> = FnPtr::<fn(i32) -> Result<i32, Exc>>::new(square_0);
    assert!((({ r.call(4,)? }) == 16));
    assert!((({ call_ref_2((r).clone(), 5,)? }) == 25));
    assert!((({ call_deduced_3(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(twice_1), 7,)? }) == 14));
    assert!(
        (({ call_forwarded_4(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(square_0), 6,)? }) == 36)
    );
    let h: Value<Holder> = Rc::new(RefCell::new(Holder {
        f: FnPtr::<fn(i32) -> Result<i32, Exc>>::new(twice_1),
    }));
    assert!((({ Holder::run(LvalueRef::bind(h.as_pointer()), 8,)? }) == 16));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
