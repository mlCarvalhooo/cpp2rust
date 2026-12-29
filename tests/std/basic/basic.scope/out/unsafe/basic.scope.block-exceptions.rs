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
pub static mut handler_runs_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn test_1() -> Result<(), Exc> {
    let mut code: i32 = 1;
    match 'try_0: {
        break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(2))));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut code: i32 = (*__object.borrow());
            (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_0)).prefix_inc();
            assert!(((code) == (2)));
            code = 3;
            assert!(((code) == (3)));
        }
        Err(__exc) => return Err(__exc),
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_0)) == (1)));
    assert!(((code) == (1)));
    Ok(())
}
pub static mut handler_runs_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn test_3() -> Result<(), Exc> {
    let mut stage: i32 = 10;
    match 'try_0: {
        let mut stage: i32 = 20;
        break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(stage))));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut thrown: i32 = (*__object.borrow());
            (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_2)).prefix_inc();
            assert!(((thrown) == (20)));
            assert!(((stage) == (10)));
        }
        Err(__exc) => return Err(__exc),
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_2)) == (1)));
    assert!(((stage) == (10)));
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    test_1()?;
    test_3()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const handler_runs_0);
    std::cell::LazyCell::force(&*&raw const handler_runs_2);
}
