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
pub unsafe fn call_with_ulong_0(
    mut g: Option<unsafe fn(u64) -> Result<u64, Exc>>,
) -> Result<u64, Exc> {
    return Ok(((g).unwrap()(3_u64)?).wrapping_add(1_u64));
}
pub unsafe fn same_type_1(mut a: u64) -> Result<u64, Exc> {
    return Ok(a);
}
pub unsafe fn via_size_t_param_2(mut b: usize) -> Result<u64, Exc> {
    return Ok((b as u64));
}
pub unsafe fn via_size_t_return_3(mut b: u64) -> Result<usize, Exc> {
    return Ok((b as usize));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct pair {
    pub a: i32,
    pub b: i32,
}
pub unsafe fn pair_scaled_4(mut p: pair, mut n: usize) -> Result<u64, Exc> {
    return Ok((((p.a as usize).wrapping_mul(n)).wrapping_add((p.b as usize)) as u64));
}
pub unsafe fn make_pair_5(mut n: usize) -> Result<pair, Exc> {
    let mut p: pair = pair {
        a: (n as i32),
        b: ((n as i32) * (2)),
    };
    return Ok(p);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(
        ((call_with_ulong_0(Some(same_type_1 as unsafe fn(u64) -> Result<u64, Exc>),)?) == (4_u64))
    );
    assert!(
        ((call_with_ulong_0(std::mem::transmute::<
            Option<unsafe fn(usize) -> Result<u64, Exc>>,
            Option<unsafe fn(u64) -> Result<u64, Exc>>,
        >(Some(
            via_size_t_param_2 as unsafe fn(usize) -> Result<u64, Exc>
        )),)?)
            == (4_u64))
    );
    assert!(
        ((call_with_ulong_0(std::mem::transmute::<
            Option<unsafe fn(u64) -> Result<usize, Exc>>,
            Option<unsafe fn(u64) -> Result<u64, Exc>>,
        >(Some(
            via_size_t_return_3 as unsafe fn(u64) -> Result<usize, Exc>
        )),)?)
            == (4_u64))
    );
    let mut original: Option<unsafe fn(usize) -> Result<u64, Exc>> =
        Some(via_size_t_param_2 as unsafe fn(usize) -> Result<u64, Exc>);
    let mut adapted: Option<unsafe fn(u64) -> Result<u64, Exc>> = std::mem::transmute::<
        Option<unsafe fn(usize) -> Result<u64, Exc>>,
        Option<unsafe fn(u64) -> Result<u64, Exc>>,
    >(original);
    let mut back: Option<unsafe fn(usize) -> Result<u64, Exc>> = std::mem::transmute::<
        Option<unsafe fn(u64) -> Result<u64, Exc>>,
        Option<unsafe fn(usize) -> Result<u64, Exc>>,
    >(adapted);
    assert!(((back) == (original)));
    assert!((((back).unwrap()(5_usize,)?) == (5_u64)));
    let mut scaled: Option<unsafe fn(pair, u64) -> Result<u64, Exc>> = std::mem::transmute::<
        Option<unsafe fn(pair, usize) -> Result<u64, Exc>>,
        Option<unsafe fn(pair, u64) -> Result<u64, Exc>>,
    >(Some(
        pair_scaled_4 as unsafe fn(pair, usize) -> Result<u64, Exc>,
    ));
    let mut p: pair = pair { a: 3, b: 4 };
    assert!((((scaled).unwrap()(p, 10_u64,)?) == (34_u64)));
    let mut make: Option<unsafe fn(u64) -> Result<pair, Exc>> =
        std::mem::transmute::<
            Option<unsafe fn(usize) -> Result<pair, Exc>>,
            Option<unsafe fn(u64) -> Result<pair, Exc>>,
        >(Some(make_pair_5 as unsafe fn(usize) -> Result<pair, Exc>));
    let mut q: pair = (make).unwrap()(5_u64)?;
    assert!(((q.a) == (5)));
    assert!(((q.b) == (10)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
