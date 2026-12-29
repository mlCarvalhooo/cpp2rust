#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn cmp_int_0(mut a: AnyPtr, mut b: AnyPtr) -> Result<i32, Exc> {
    let mut x: i32 = (a.reinterpret_cast::<i32>().read());
    let mut y: i32 = (b.reinterpret_cast::<i32>().read());
    return Ok((((x > y) as i32) - ((x < y) as i32)));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([5, 2, 9, 1, 7, 3, 8, 4])));
    libcc2rs::c_qsort(
        ((arr.decay()).to_any()),
        (8_usize),
        (::std::mem::size_of::<i32>()),
        (FnPtr::<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>::new(cmp_int_0)),
    )?;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 7) {
            'for_body: {
                assert!(({ ((*arr.borrow())[(i) as usize] <= (*arr.borrow())[(i + 1) as usize]) }));
            }
            i.prefix_inc();
        }
    }
    let key: Value<i32> = Rc::new(RefCell::new(7));
    let mut hit: Ptr<i32> = libcc2rs::c_bsearch(
        ((key.as_pointer()).to_any()),
        ((arr.decay()).to_any()),
        (8_usize),
        (::std::mem::size_of::<i32>()),
        (FnPtr::<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>::new(cmp_int_0)),
    )?
    .reinterpret_cast::<i32>();
    assert!((!((hit).is_null())));
    assert!(((hit.read()) == 7));
    let miss_key: Value<i32> = Rc::new(RefCell::new(42));
    let mut miss: Ptr<i32> = libcc2rs::c_bsearch(
        ((miss_key.as_pointer()).to_any()),
        ((arr.decay()).to_any()),
        (8_usize),
        (::std::mem::size_of::<i32>()),
        (FnPtr::<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>::new(cmp_int_0)),
    )?
    .reinterpret_cast::<i32>();
    assert!(((miss).is_null()));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
