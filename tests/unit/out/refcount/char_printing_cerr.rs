#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    object!(mut vec_, (CxxVector<u8>), |vec_| CxxVector::construct(
        (vec_),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([195_u8, 167_u8,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut i: i32 = 27;
    let str: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"bar.")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_str = DestroyGuard::new(&str);
    _ = write!(libcc2rs::cerr(), "{:} a", i,);
    _ = libcc2rs::cerr().write_all(
        &([
            (&[((vec_).element((0_usize)).read()) as u8] as &[u8]),
            (&[((vec_).element((1_usize)).read()) as u8] as &[u8]),
            (&[('o' as i8) as u8] as &[u8]),
            (&(*str.borrow())
                .split_last()
                .unwrap()
                .1
                .iter()
                .map(|&c| c as u8)
                .collect::<Vec<u8>>() as &[u8]),
            (b"\n" as &[u8]),
        ]
        .concat()),
    );
    _ = write!(libcc2rs::cerr(), "0x{:x}", 27,);
    _ = libcc2rs::cerr().write_all(
        &([
            (b" a\xc3\xa7ordas?" as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
            (b"Sim, 0x" as &[u8]),
        ]
        .concat()),
    );
    _ = write!(libcc2rs::cerr(), "{:x}.\n", i,);
    _ = write!(libcc2rs::cerr(), "Hello, World!\n",);
    _ = libcc2rs::cerr().write_all(
        &([
            (&[((vec_).element((0_usize)).read()) as u8] as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
            (&[((vec_).element((1_usize)).read()) as u8] as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
        ]
        .concat()),
    );
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
