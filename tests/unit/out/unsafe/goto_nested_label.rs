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
pub unsafe fn scan_0(mut n: i32) -> Result<i32, Exc> {
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                let mut j: i32 = 0_i32;
                goto_block!({
                    '__entry: {
                        j = 0;
                        'loop_: while ((j) < (10)) {
                            if ((j) == (5)) {
                                goto!('next);
                            }
                            total += 1;
                            j.postfix_inc();
                        }
                        total += 100;
                    }
                    'next: {
                        total += 1000;
                    }
                });
            }
            i.postfix_inc();
        }
    }
    return Ok(total);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((scan_0(2,)?) == (2010)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
