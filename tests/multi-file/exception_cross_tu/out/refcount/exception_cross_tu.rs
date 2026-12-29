#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn twice_0(mut x: i32) -> Result<i32, Exc> {
    return Ok((({ check_1(x)? }) * 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    _ = printf!(b"%d\n", ({ twice_0(1,)? }));
    _ = printf!(
        b"%d\n",
        ({ try_check_2(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(twice_0), 0,)? })
    );
    return Ok(0);
}
pub fn check_1(mut x: i32) -> Result<i32, Exc> {
    if (x == 0) {
        return Err(Exc::Int(Rc::new(RefCell::new(5))));
    }
    return Ok(x);
}
pub fn try_check_2(mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>>, mut x: i32) -> Result<i32, Exc> {
    match 'try_0: {
        return Ok(({ propagate!(break 'try_0, fn_.call(x,)) }));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            return Ok(e);
        }
        Err(__exc) => return Err(__exc),
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_init_globals() {}
