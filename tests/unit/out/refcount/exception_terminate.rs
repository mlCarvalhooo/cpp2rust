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
thread_local!(
    pub static global_1: Value<i32> = Rc::new(RefCell::new(({ check_0(1).unwrap() })));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Guard {
    #[offset(0)]
    pub x: i32,
}
impl Guard {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, x).write(x);
    }
}
impl Destructible for Guard {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ check_0(this.with(|__s| __s.x)).unwrap() });
    }
}
pub fn never_throws_2(mut x: i32) -> Result<i32, Exc> {
    match 'try_0: {
        ({ propagate!(break 'try_0, check_0(x,)) });
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Char(__object)) => {
            return Ok(1);
        }
        Err(__exc) => panic!("uncaught exception: {:?}", __exc),
    }
    return Ok(({ check_0(x).unwrap() }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ check_0(global_1.with(|rc| *rc.borrow()))? });
    {
        object!(guard, Guard::constructor_1(1));
    }
    match 'try_0: {
        ({ propagate!(break 'try_0, never_throws_2(1,)) });
        ({ propagate!(break 'try_0, never_throws_2(0,)) });
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            _ = printf!(b"not reached\n");
        }
        Err(__exc) => return Err(__exc),
    }
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {
    let _ = global_1.with(|_| ());
}
