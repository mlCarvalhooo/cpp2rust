#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn classify_0(mut x: Ptr<i32>) -> Result<i32, Exc> {
    {
        return Ok((x.read()));
    }
    return Ok(1);
}
pub fn classify_1(mut x: i64) -> Result<i32, Exc> {
    {
        {
            return Ok(2);
        }
    }
    return Ok(1);
}
pub fn classify_2(mut x: i32) -> Result<i32, Exc> {
    {
        {}
    }
    return Ok(1);
}
pub fn keep_both_3(mut x: i32) -> Result<i32, Exc> {
    {
        return Ok((x + 1));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn widen_4(mut v: u32) -> Result<u64, Exc> {
    {}
    return Ok((v as u64));
}
pub fn widen_5(mut v: u64) -> Result<u64, Exc> {
    {
        let mut hi: u64 = v;
        hi <<= 32;
        return Ok(hi);
    }
    return Ok(v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let v: Value<i32> = Rc::new(RefCell::new(7));
    assert!((({ classify_0((v.as_pointer()),)? }) == 7));
    assert!((({ classify_1(1_i64,)? }) == 2));
    assert!((({ classify_2(1,)? }) == 1));
    assert!((({ keep_both_3(1,)? }) == 2));
    assert!((({ widen_4(1_u32,)? }) == 1_u64));
    assert!((({ widen_5(1_u64,)? }) == 4294967296_u64));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
