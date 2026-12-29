#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static body_runs_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static handler_runs_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn recover_2(mut fallback: i32) -> Result<i32, Exc> {
    match 'try_0: {
        (*body_runs_0.with(Value::clone).borrow_mut()).prefix_inc();
        break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(8))));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut thrown: i32 = (*__object.borrow());
            (*handler_runs_1.with(Value::clone).borrow_mut()).prefix_inc();
            return Ok((fallback + thrown));
        }
        Err(__exc) => return Err(__exc),
    }
    panic!("ub: non-void function does not return a value")
}
pub fn test_3() -> Result<(), Exc> {
    assert!((({ recover_2(30,)? }) == 38));
    assert!((body_runs_0.with(|rc| *rc.borrow()) == 1));
    assert!((handler_runs_1.with(|rc| *rc.borrow()) == 1));
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ test_3()? });
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {
    let _ = body_runs_0.with(|_| ());
    let _ = handler_runs_1.with(|_| ());
}
