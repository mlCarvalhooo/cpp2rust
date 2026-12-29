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
pub unsafe fn test_fputc_0() -> Result<(), Exc> {
    _ = libc::fputc(('H' as i32), (c_stdout()));
    _ = libc::fputc(('i' as i32), (c_stdout()));
    _ = libc::fputc(('\n' as i32), (c_stdout()));
    Ok(())
}
pub unsafe fn test_fputs_1() -> Result<(), Exc> {
    _ = libc::fputs(((c"hello".as_ptr().cast_mut()).cast_const()), (c_stdout()));
    _ = libc::fputc(('\n' as i32), (c_stdout()));
    let mut s: *const libc::c_char = (c"from variable".as_ptr().cast_mut()).cast_const();
    _ = libc::fputs((s), (c_stdout()));
    _ = libc::fputc(('\n' as i32), (c_stdout()));
    let mut buf: [libc::c_char; 4] = [
        (('b' as i32) as libc::c_char),
        (('u' as i32) as libc::c_char),
        (('f' as i32) as libc::c_char),
        (('\0' as i32) as libc::c_char),
    ];
    _ = libc::fputs(((buf.as_mut_ptr()).cast_const()), (c_stdout()));
    _ = libc::fputc(('\n' as i32), (c_stdout()));
    Ok(())
}
pub unsafe fn test_puts_2() -> Result<(), Exc> {
    _ = libc::puts(((c"puts hello".as_ptr().cast_mut()).cast_const()));
    let mut s: *const libc::c_char = (c"puts variable".as_ptr().cast_mut()).cast_const();
    _ = libc::puts((s));
    Ok(())
}
pub unsafe fn test_fileno_3() -> Result<(), Exc> {
    assert!(((libc::fileno((c_stdin()))) == (0)));
    assert!(((libc::fileno((c_stdout()))) == (1)));
    assert!(((libc::fileno((c_stderr()))) == (2)));
    let mut file: *const libc::c_char =
        (c"cpp2rust_fileno_test.tmp".as_ptr().cast_mut()).cast_const();
    let mut fp: *mut ::libc::FILE = libc::fopen((file), ((c"wb".as_ptr().cast_mut()).cast_const()));
    assert!((!((fp).is_null())));
    assert!(((libc::fileno((fp))) > (2)));
    _ = libc::fclose((fp));
    assert!(((libc::unlink((file))) == (0)));
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    test_fputc_0()?;
    test_fputs_1()?;
    test_puts_2()?;
    test_fileno_3()?;
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
