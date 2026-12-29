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
    let set: Value<CFdSet> = Rc::new(RefCell::new(Default::default()));
    (set.as_pointer()).with_mut(|__s| __s.zero());
    assert!(
        (!(if (set.as_pointer()).with(|__s| __s.isset((3))) {
            1
        } else {
            0
        } != 0))
    );
    (set.as_pointer()).with_mut(|__s| __s.set((3)));
    assert!(
        (if (set.as_pointer()).with(|__s| __s.isset((3))) {
            1
        } else {
            0
        } != 0)
    );
    (set.as_pointer()).with_mut(|__s| __s.clr((3)));
    assert!(
        (!(if (set.as_pointer()).with(|__s| __s.isset((3))) {
            1
        } else {
            0
        } != 0))
    );
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
