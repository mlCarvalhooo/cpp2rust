#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn call_with_ulong_0(mut g: FnPtr<fn(u64) -> Result<u64, Exc>>) -> Result<u64, Exc> {
    return Ok(({ g.call(3_u64)? }).wrapping_add(1_u64));
}
pub fn same_type_1(mut a: u64) -> Result<u64, Exc> {
    return Ok(a);
}
pub fn via_size_t_param_2(mut b: usize) -> Result<u64, Exc> {
    return Ok((b as u64));
}
pub fn via_size_t_return_3(mut b: u64) -> Result<usize, Exc> {
    return Ok((b as usize));
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct pair {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn pair_scaled_4(mut p: pair, mut n: usize) -> Result<u64, Exc> {
    return Ok((((p.a as usize).wrapping_mul(n)).wrapping_add((p.b as usize)) as u64));
}
pub fn make_pair_5(mut n: usize) -> Result<pair, Exc> {
    let mut p: pair = pair {
        a: (n as i32),
        b: ((n as i32) * 2),
    };
    return Ok(p);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!(
        (({ call_with_ulong_0(FnPtr::<fn(u64) -> Result<u64, Exc>>::new(same_type_1),)? })
            == 4_u64)
    );
    assert!(
        (({
            call_with_ulong_0(
                (FnPtr::<fn(usize) -> Result<u64, Exc>>::new(via_size_t_param_2)).cast::<fn(
                    u64,
                )
                    -> Result<
                    u64,
                    Exc,
                >>(
                ),
            )?
        }) == 4_u64)
    );
    assert!(
        (({
            call_with_ulong_0(
                FnPtr::<fn(u64) -> Result<usize, Exc>>::new(via_size_t_return_3).cast::<fn(
                    u64,
                )
                    -> Result<
                    u64,
                    Exc,
                >>(
                ),
            )?
        }) == 4_u64)
    );
    let mut original: FnPtr<fn(usize) -> Result<u64, Exc>> =
        FnPtr::<fn(usize) -> Result<u64, Exc>>::new(via_size_t_param_2);
    let mut adapted: FnPtr<fn(u64) -> Result<u64, Exc>> =
        original.cast::<fn(u64) -> Result<u64, Exc>>();
    let mut back: FnPtr<fn(usize) -> Result<u64, Exc>> =
        adapted.cast::<fn(usize) -> Result<u64, Exc>>();
    assert!(({ (back).clone() } == { (original).clone() }));
    assert!((({ back.call(5_usize,)? }) == 5_u64));
    let mut scaled: FnPtr<fn(pair, u64) -> Result<u64, Exc>> = FnPtr::<
        fn(pair, usize) -> Result<u64, Exc>,
    >::new(pair_scaled_4)
    .cast::<fn(pair, u64) -> Result<u64, Exc>>();
    let mut p: pair = pair { a: 3, b: 4 };
    assert!((({ scaled.call(p, 10_u64,)? }) == 34_u64));
    let mut make: FnPtr<fn(u64) -> Result<pair, Exc>> =
        FnPtr::<fn(usize) -> Result<pair, Exc>>::new(make_pair_5)
            .cast::<fn(u64) -> Result<pair, Exc>>();
    let mut q: pair = ({ make.call(5_u64)? });
    assert!((q.a == 5));
    assert!((q.b == 10));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
