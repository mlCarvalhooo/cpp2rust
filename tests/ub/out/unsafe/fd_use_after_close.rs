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
    let mut fd: i32 = libc::open(
        (c"/dev/null".as_ptr().cast_mut()).cast_const() as *const i8,
        ::libc::O_RDONLY as i32,
    );
    _ = libc::close((fd));
    let mut buf: [libc::c_char; 4] = [(0 as libc::c_char); 4];
    let mut n: isize = libc::read(
        (fd),
        (buf.as_mut_ptr() as *mut ::libc::c_void),
        (::std::mem::size_of::<[libc::c_char; 4]>()),
    );
    return Ok(if ((n) == (-1_i32 as isize)) { 0 } else { 1 });
}
pub unsafe fn __cpp2rust_init_globals() {}
