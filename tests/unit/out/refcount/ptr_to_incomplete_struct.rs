#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    let mut fp: Ptr<CFile> = libcc2rs::c_stdout();
    let mut p: AnyPtr = (fp).to_any();
    let mut fp2: Ptr<CFile> = p.reinterpret_cast::<CFile>();
    assert!(({ (fp).clone() } == { (fp2).clone() }));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
