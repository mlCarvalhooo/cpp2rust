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
pub unsafe fn get_0(v: LvalueRef<Const<CxxVector<i32>>>, mut i: usize) -> Result<i32, Exc> {
    let v = (v.as_ptr() as *const CxxVector<i32>);
    return Ok((*(*v).at((i))?));
}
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
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut p: *mut CxxVector<i32> = (&mut v as *mut CxxVector<i32>);
    (*(v).at((0_usize))?) += 5;
    let mut second: *mut i32 = ((*p).at((1_usize))?);
    (*second) = get_0(LvalueRef::bind(&v), 0_usize)?;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*(v).at((0_usize))?),
        (get_0(LvalueRef::bind(&v), 1_usize)?),
        (*(*p).at((2_usize))?),
    );
    match 'try_0: {
        (*propagate!(break 'try_0, (*p).at((3_usize)))) = 1;
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(__exc) => {
            libc::printf(c"out of range\n".as_ptr() as *const libc::c_char);
        }
    }
    match 'try_0: {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (propagate!(break 'try_0, get_0(LvalueRef::bind(&v), 4_usize,))),
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(__exc) => {
            libc::printf(c"out of range\n".as_ptr() as *const libc::c_char);
        }
    }
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
