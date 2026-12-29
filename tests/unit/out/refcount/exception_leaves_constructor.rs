#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn check_0(mut x: i32) -> Result<i32, Exc> {
    if (x == 0) {
        return Err(Exc::Int(Rc::new(RefCell::new(0))));
    }
    return Ok(x);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Checked {
    #[offset(0)]
    pub value: i32,
}
impl Checked {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(({ check_0(value).expect("unsupported exception") }));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    match 'try_0: {
        object!(a, Checked::constructor_1(1));
        object!(
            b,
            Checked::constructor_1(({ propagate!(break 'try_0, check_0(0,)) }))
        );
        return Ok(1);
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            _ = printf!(b"caught\n");
        }
        Err(__exc) => return Err(__exc),
    }
    match 'try_0: {
        object!(a, Checked::constructor_1(0));
        return Ok(1);
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {}
        Err(__exc) => return Err(__exc),
    }
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
