#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn for_test_0(mut n: i32) -> Result<i32, Exc> {
    let mut x: i32 = 0;
    {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                x += 1;
                if (x == 100) {
                    break 'loop_;
                }
                {
                    let mut k: i32 = 0;
                    let mut w: i32 = 0;
                    'loop_: while (w < j) {
                        'for_body: {
                            break 'loop_;
                        }
                        {
                            {
                                w += 1;
                                k += 1
                            };
                            i += k
                        };
                    }
                }
                x = (x + 1);
            }
            {
                j = i;
                i += 1
            };
        }
    }
    return Ok(x);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!((({ for_test_0(200,)? }) == 400));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
