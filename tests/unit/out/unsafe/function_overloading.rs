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
pub unsafe fn foo_0(mut x: i32) -> Result<i32, Exc> {
    return Ok(x);
}
pub unsafe fn foo_1(mut x: *mut i32) -> Result<i32, Exc> {
    return Ok((*x));
}
pub unsafe fn foo_2(mut x: *mut i32, mut y: *mut i32) -> Result<i32, Exc> {
    return Ok(((*x) + (*y)));
}
pub unsafe fn foo_3(mut x: *mut i32, mut y: *mut i32, z: LvalueRef<i32>) -> Result<i32, Exc> {
    let z = (z.as_ptr() as *mut i32);
    return Ok((((*x) + (*y)) + (*z)));
}
pub unsafe fn bar_4(x: LvalueRef<i32>) -> Result<i32, Exc> {
    let x = (x.as_ptr() as *mut i32);
    return Ok((*x));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Foo {
    __empty: u8,
}
impl Foo {
    pub unsafe fn foo_1(this: LvalueRef<Const<Self>>) -> Result<(), Exc> {
        let this = (this.as_ptr() as *const Foo);
        Ok(())
    }
    pub unsafe fn foo_2(this: LvalueRef<Self>) -> Result<(), Exc> {
        let this = (this.as_ptr() as *mut Foo);
        Ok(())
    }
    pub unsafe fn method_3(this: LvalueRef<Self>, mut x: i32) -> Result<(), Exc> {
        let this = (this.as_ptr() as *mut Foo);
        Ok(())
    }
    pub unsafe fn method_4(this: LvalueRef<Const<Self>>, mut x: i32) -> Result<(), Exc> {
        let this = (this.as_ptr() as *const Foo);
        Ok(())
    }
    pub unsafe fn method2_5(
        this: LvalueRef<Const<Self>>,
        mut x: i32,
        mut y: i32,
    ) -> Result<(), Exc> {
        let this = (this.as_ptr() as *const Foo);
        Ok(())
    }
    pub unsafe fn method2_6(
        this: LvalueRef<Const<Self>>,
        mut x: f64,
        mut y: f64,
    ) -> Result<(), Exc> {
        let this = (this.as_ptr() as *const Foo);
        Ok(())
    }
}
pub unsafe fn func_5(mut x: i32) -> Result<i32, Exc> {
    return Ok(1);
}
pub unsafe fn func_6(mut x: *mut i32) -> Result<i32, Exc> {
    return Ok(1);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    let mut x: i32 = 1;
    let mut out: i32 = 0;
    out += foo_0(0)?;
    out += foo_1((&mut x as *mut i32))?;
    out += bar_4(LvalueRef::bind(&mut x))?;
    out += ({
        let _x: *mut i32 = (&mut x as *mut i32);
        let _y: *mut i32 = (&mut x as *mut i32);
        let _z: *mut i32 = &mut x;
        foo_3(_x, _y, LvalueRef::bind(_z))?
    });
    out += ({
        let _x: *mut i32 = (&mut x as *mut i32);
        let _y: *mut i32 = (&mut x as *mut i32);
        foo_2(_x, _y)?
    });
    let mut bar: i32 = 5;
    out += (((bar) + (foo_0(0)?)) + (foo_1((&mut x as *mut i32))?));
    let mut foo1: Foo = <Foo>::default();
    let foo2: Foo = <Foo>::default();
    Foo::foo_2(LvalueRef::bind(&raw mut foo1))?;
    Foo::method_3(LvalueRef::bind(&raw mut foo1), 1)?;
    Foo::foo_1(LvalueRef::bind(&raw const foo2))?;
    Foo::method_4(LvalueRef::bind(&raw const foo2), 2)?;
    assert!(((out) == (13)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
