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
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Owner {
    pub p: *mut i32,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).p).write((Box::leak(Box::new(v)) as *mut i32));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Owner>) {
        let o = (o.as_ptr() as *mut Owner);
        (&raw mut (*this).p).write((*o).p);
        (*o).p = std::ptr::null_mut();
    }
    pub unsafe fn take(this: LvalueRef<Self>) -> Result<FnPtr<fn() -> Result<i32, Exc>>, Exc> {
        let this = (this.as_ptr() as *mut Owner);
        return Ok(lambda!(
            {
                #[move_constructor(Owner::constructor_3)]
                let self_: Owner = {
                    let mut __v: Owner = ZeroInitialization::zero_init();
                    Owner::constructor_3(&raw mut __v, RvalueRef::bind(&mut (*this)));
                    __v
                };
            },
            || -> Result<i32, Exc> {
                return Ok((*self_.p));
            }
        ));
    }
}
impl Destructible for Owner {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Owner);
        {
            let __p = (*this).p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    object!(o, Owner::constructor_1(5));
    let mut f: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            #[move_constructor(Owner::constructor_3)]
            let h: Owner = {
                let mut __v: Owner = ZeroInitialization::zero_init();
                Owner::constructor_3(&raw mut __v, RvalueRef::bind(&mut o));
                __v
            };
        },
        || -> Result<i32, Exc> {
            return Ok((*h.p));
        }
    );
    let _dtor_f = DestroyGuard::new(&raw mut f);
    assert!(((o.p).is_null()));
    assert!(((f.call()?) == (5)));
    let mut g: FnPtr<fn() -> Result<i32, Exc>> = f.move_from();
    let _dtor_g = DestroyGuard::new(&raw mut g);
    assert!(((g.call()?) == (5)));
    let mut total: i32 = 0;
    let mut consume: FnPtr<fn() -> Result<(), Exc>> = lambda!(
        {
            #[move_constructor(Owner::constructor_3)]
            let h: Owner = {
                let mut __v: Owner = ZeroInitialization::zero_init();
                Owner::constructor_1(&raw mut __v, 7);
                __v
            };
            let total: *mut i32 = &mut total;
        },
        || -> Result<(), Exc> {
            (*total) += (*h.p);
            (*h.p) = 0;
            Ok(())
        }
    );
    let _dtor_consume = DestroyGuard::new(&raw mut consume);
    consume.call()?;
    consume.call()?;
    assert!(((total) == (7)));
    object!(o2, Owner::constructor_1(9));
    let mut t: FnPtr<fn() -> Result<i32, Exc>> = Owner::take(LvalueRef::bind(&raw mut o2))?;
    let _dtor_t = DestroyGuard::new(&raw mut t);
    assert!(((o2.p).is_null()));
    assert!(((t.call()?) == (9)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
