#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn get_0(v: LvalueRef<Const<CxxVector<i32>>>, mut i: usize) -> Result<i32, Exc> {
    let v = v.const_cast();
    return Ok((({ (*v.upgrade().deref()).at((i))? }).read()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut p: Ptr<CxxVector<i32>> = (v.as_pointer());
    {
        ({ (*v.borrow()).at((0_usize))? }).with_mut(|__v| *__v = *__v + 5)
    };
    let mut second: Ptr<i32> = ({ (*p.upgrade().deref()).at((1_usize))? });
    let __rhs = ({ get_0(LvalueRef::bind(v.as_pointer()), 0_usize)? });
    second.write(__rhs);
    _ = printf!(
        b"%d %d %d\n",
        (({ (*v.borrow()).at((0_usize))? }).read()),
        ({ get_0(LvalueRef::bind(v.as_pointer()), 1_usize,)? }),
        (({ (*p.upgrade().deref()).at((2_usize))? }).read())
    );
    match 'try_0: {
        ({ propagate!(break 'try_0, (*p.upgrade().deref()).at((3_usize))) }).write(1);
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(__exc) => {
            _ = printf!(b"out of range\n");
        }
    }
    match 'try_0: {
        _ = printf!(
            b"%d\n",
            ({
                propagate!(
                    break 'try_0,
                    get_0(LvalueRef::bind(v.as_pointer()), 4_usize,)
                )
            })
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(__exc) => {
            _ = printf!(b"out of range\n");
        }
    }
    return Ok(0);
}
pub fn __cpp2rust_init_globals() {}
