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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    let mut f: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            let v: CxxVector<i32> = {
                let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                Constructor::construct((&raw mut __v), ((&mut v).bind_lvalue_const(),));
                __v
            };
        },
        || -> Result<i32, Exc> {
            return Ok((((v).size()) as i32));
        }
    );
    let _dtor_f = DestroyGuard::new(&raw mut f);
    let mut g: FnPtr<fn() -> Result<i32, Exc>> = f.copy_from();
    let _dtor_g = DestroyGuard::new(&raw mut g);
    let mut h: FnPtr<fn() -> Result<i32, Exc>> = f.move_from();
    let _dtor_h = DestroyGuard::new(&raw mut h);
    assert!(((g.call()?) == (2)));
    assert!(((h.call()?) == (2)));
    assert!(((f.call()?) == (0)));
    let mut p: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            let u: Option<Box<i32>> = Some(new_object::<i32, _, _>(5));
        },
        || -> Result<i32, Exc> {
            return Ok(
                if !((u)
                    .as_deref_mut()
                    .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
                .is_null()
                {
                    (*(u)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                } else {
                    0
                },
            );
        }
    );
    let _dtor_p = DestroyGuard::new(&raw mut p);
    let mut q: FnPtr<fn() -> Result<i32, Exc>> = p.move_from();
    let _dtor_q = DestroyGuard::new(&raw mut q);
    assert!(((q.call()?) == (5)));
    assert!(((p.call()?) == (0)));
    let mut n: i32 = 0;
    let mut inner: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            let n: i32 = n;
        },
        || -> Result<i32, Exc> {
            return Ok((*n.prefix_inc()));
        }
    );
    let mut outer: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            let inner: FnPtr<fn() -> Result<i32, Exc>> = inner.copy_from();
        },
        || -> Result<i32, Exc> {
            return Ok(inner.call()?);
        }
    );
    assert!(((outer.call()?) == (1)));
    let mut outer2: FnPtr<fn() -> Result<i32, Exc>> = outer.copy_from();
    assert!(((outer2.call()?) == (2)));
    assert!(((outer.call()?) == (2)));
    let mut outer3: FnPtr<fn() -> Result<i32, Exc>> = outer.move_from();
    assert!(((outer3.call()?) == (3)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
