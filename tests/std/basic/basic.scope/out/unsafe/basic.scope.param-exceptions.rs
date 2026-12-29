#![deny(unused_must_use)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut body_runs_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut handler_runs_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn recover_2(mut fallback: i32) -> Result<i32, Exc> {
    match 'try_0: {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut body_runs_0)).prefix_inc();
        break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(8))));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut thrown: i32 = (*__object.borrow());
            (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_1)).prefix_inc();
            return Ok(((fallback) + (thrown)));
        }
        Err(__exc) => return Err(__exc),
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn test_3() -> Result<(), Exc> {
    assert!(((recover_2(30,)?) == (38)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut body_runs_0)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_1)) == (1)));
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    test_3()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const body_runs_0);
    std::cell::LazyCell::force(&*&raw const handler_runs_1);
}
