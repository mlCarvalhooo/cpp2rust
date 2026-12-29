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
pub unsafe fn unused_param_0(mut x: i32) -> Result<(), Exc> {
    Ok(())
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct NonTrivial {
    pub data: CxxVector<i32>,
}
impl NonTrivial {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<NonTrivial>) {
        let _a0 = (_a0.as_ptr() as *mut NonTrivial);
        Constructor::construct((&raw mut (*this).data), ((&mut (*_a0).data).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).data), ());
    }
}
pub unsafe fn unused_ref_param_1(x: LvalueRef<Const<NonTrivial>>) -> Result<(), Exc> {
    let x = (x.as_ptr() as *const NonTrivial);
    Ok(())
}
pub unsafe fn unused_ptr_param_2(mut p: *const NonTrivial) -> Result<(), Exc> {
    Ok(())
}
pub static mut side_effect_counter_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn bump_and_return_4() -> Result<i32, Exc> {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)).prefix_inc();
    return Ok((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder {
    pub field: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct NonCopyable {
    pub value: Option<Box<i32>>,
}
impl NonCopyable {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<NonCopyable>) {
        let _a0 = (_a0.as_ptr() as *mut NonCopyable);
        (&raw mut (*this).value).write(((*_a0).value).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(None);
    }
}
pub unsafe fn unused_noncopyable_param_5(x: LvalueRef<Const<NonCopyable>>) -> Result<(), Exc> {
    let x = (x.as_ptr() as *const NonCopyable);
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    unused_param_0(42)?;
    let mut y: i32 = 5;
    let mut z: i32 = {
        7
    };
    assert!(((z) == (7)));
    let mut counter: i32 = 0;
    let mut w: i32 = {
        {
            counter = 3
        };
        counter
    };
    assert!(((w) == (3)));
    assert!(((counter) == (3)));
    _ = &(bump_and_return_4()?);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (1)));
    let mut v: i32 = {
        _ = &(bump_and_return_4()?);
        99
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (2)));
    assert!(((v) == (99)));
    _ = ();
    _ = ();
    let mut err: i32 = 0;
    _ = (&(err = 42));
    assert!(((err) == (42)));
    let mut chosen: i32 = {
        _ = &(err = 7);
        123
    };
    assert!(((err) == (7)));
    assert!(((chosen) == (123)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut side_effect_counter_3)) == (2)));
    let mut storage: i32 = 11;
    let mut p: *mut i32 = (&mut storage as *mut i32);
    let mut arr: [i32; 3] = [1, 2, 3];
    let mut h: Holder = Holder { field: 17 };
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    object!(nt, NonTrivial::constructor_1());
    unused_ref_param_1(LvalueRef::bind(&nt))?;
    unused_ptr_param_2((&mut nt as *mut NonTrivial).cast_const())?;
    let mut g: NonCopyable = NonCopyable {
        value: Some(new_object::<i32, _, _>(9)),
    };
    let _dtor_g = DestroyGuard::new(&raw mut g);
    _ = ();
    unused_noncopyable_param_5(LvalueRef::bind(&g))?;
    assert!(
        ((*(g.value)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (9))
    );
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const side_effect_counter_3);
}
