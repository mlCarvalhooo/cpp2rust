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
pub static mut counter_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut inc_1: std::cell::LazyCell<FnPtr<fn(i32) -> Result<i32, Exc>>> =
    std::cell::LazyCell::new(|| unsafe {
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
            unsafe {
                return Ok(((x) + (1)));
            }
        })
    });
pub static mut bump_2: std::cell::LazyCell<FnPtr<fn() -> Result<i32, Exc>>> =
    std::cell::LazyCell::new(|| unsafe {
        FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
            unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)).postfix_inc();
                return Ok((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)));
            }
        })
    });
pub unsafe fn apply_3(mut f: FnPtr<fn(i32) -> Result<i32, Exc>>, mut x: i32) -> Result<i32, Exc> {
    return Ok(f.call(x)?);
}
pub unsafe fn by_ref_4(v: LvalueRef<Const<i32>>) -> Result<i32, Exc> {
    let v = (v.as_ptr() as *const i32);
    return Ok(((*v) * (2)));
}
pub static mut twice_next_5: std::cell::LazyCell<FnPtr<fn(i32) -> Result<i32, Exc>>> =
    std::cell::LazyCell::new(|| unsafe {
        FnPtr::<fn(i32) -> Result<i32, Exc>>::new(|mut x: i32| -> Result<i32, Exc> {
            unsafe {
                return Ok({
                    temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
                    ({
                        _ = temporary!(__tmp_0 = ((x) + (1)));
                        by_ref_4(LvalueRef::bind(&mut __tmp_0))?
                    })
                });
            }
        })
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut inc_1)).call(41,)?) == (42)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut bump_2)).call()?;
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut bump_2)).call()?) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)) == (2)));
    assert!(
        ((apply_3(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut inc_1)).copy_from(),
            1,
        )?) == (2))
    );
    let mut copy: FnPtr<fn(i32) -> Result<i32, Exc>> =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut inc_1)).copy_from();
    assert!(((copy.call(9,)?) == (10)));
    let mut fp: Option<unsafe fn(i32) -> Result<i32, Exc>> =
        Some(|mut x: i32| -> Result<i32, Exc> {
            unsafe {
                return Ok(((x) + (1)));
            }
        });
    assert!((((fp).unwrap()(-1_i32,)?) == (0)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut twice_next_5)).call(4,)?) == (10)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const counter_0);
    std::cell::LazyCell::force(&*&raw const inc_1);
    std::cell::LazyCell::force(&*&raw const bump_2);
    std::cell::LazyCell::force(&*&raw const twice_next_5);
}
