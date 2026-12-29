#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn pick_0(mut x: i32) -> Result<i32, Exc> {
    return Ok(x);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub j: i32,
    #[offset(4)]
    pub k: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        {
            S {
                j: 10,
                k: (({
                    FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
                        {
                            return Ok(3);
                        }
                    })
                    .call()
                    .expect("unsupported exception")
                }) + 1),
            }
        }
    }
}
thread_local!(
    pub static g_1: Value<i32> = Rc::new(RefCell::new(
        ({
            FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
                {
                    let mut s: i32 = 0;
                    {
                        let mut i: i32 = 1;
                        'loop_: while (i <= 4) {
                            'for_body: {
                                s += i;
                            }
                            i.postfix_inc();
                        }
                    }
                    return Ok(s);
                }
            })
            .call()
            .unwrap()
        }),
    ));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    assert!(
        (({
            pick_0(
                ({
                    FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
                        {
                            return Ok(237);
                        }
                    })
                    .call()?
                }),
            )?
        }) == 237)
    );
    assert!((({ pick_0(1,)? }) == 1));
    let mut s: S = <S>::default();
    assert!((s.k == 4));
    assert!((g_1.with(|rc| *rc.borrow()) == 10));
    let a: Value<i32> = Rc::new(RefCell::new(2));
    let mut c: i32 = ({
        lambda!(
            {
                let a: Ptr<i32> = a.as_pointer();
            },
            || -> Result<i32, Exc> {
                a.with_mut(|__v| __v.postfix_inc());
                return Ok(((a.read()) * 10));
            }
        )
        .call()?
    });
    assert!((c == 30));
    assert!(({ ((*a.borrow()) == 3) }));
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {
    let _ = g_1.with(|_| ());
}
