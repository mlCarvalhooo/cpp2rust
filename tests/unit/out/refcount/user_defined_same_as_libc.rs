#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fopen_0(mut path: Ptr<i8>, mut mode: Ptr<i8>) -> Result<Ptr<CFile>, Exc> {
    return Ok(Ptr::null());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let mut fp: Ptr<CFile> = ({
        fopen_0(
            Ptr::<i8>::from_string_literal(b"irrelevant-file"),
            Ptr::<i8>::from_string_literal(b"r"),
        )?
    });
    assert!(((fp).is_null()));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
