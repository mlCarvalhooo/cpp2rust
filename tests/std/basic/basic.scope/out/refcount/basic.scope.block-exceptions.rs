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
    pub static handler_runs_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn test_1() -> Result<(), Exc> {
    let mut code: i32 = 1;
    match 'try_0: {
        break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(2))));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut code: i32 = (*__object.borrow());
            (*handler_runs_0.with(Value::clone).borrow_mut()).prefix_inc();
            assert!((code == 2));
            code = 3;
            assert!((code == 3));
        }
        Err(__exc) => return Err(__exc),
    }
    assert!((handler_runs_0.with(|rc| *rc.borrow()) == 1));
    assert!((code == 1));
    Ok(())
}
thread_local!(
    pub static handler_runs_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn test_3() -> Result<(), Exc> {
    let mut stage: i32 = 10;
    match 'try_0: {
        let mut stage: i32 = 20;
        break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(stage))));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut thrown: i32 = (*__object.borrow());
            (*handler_runs_2.with(Value::clone).borrow_mut()).prefix_inc();
            assert!((thrown == 20));
            assert!((stage == 10));
        }
        Err(__exc) => return Err(__exc),
    }
    assert!((handler_runs_2.with(|rc| *rc.borrow()) == 1));
    assert!((stage == 10));
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ test_1()? });
    ({ test_3()? });
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {
    let _ = handler_runs_0.with(|_| ());
    let _ = handler_runs_2.with(|_| ());
}
