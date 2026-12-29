#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn strlen_0(mut s: Ptr<i8>) -> Result<usize, Exc> {
    let mut count: usize = 0_usize;
    'loop_: while ((s.postfix_inc().read()) != 0) {
        count.prefix_inc();
    }
    return Ok(count);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ('s' as i8),
        ('t' as i8),
        ('r' as i8),
    ])));
    return Ok((({ strlen_0(s.decay())? }) as i32));
}
pub fn __cpp2rust_init_globals() {}
