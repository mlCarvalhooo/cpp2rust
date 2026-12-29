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
pub unsafe fn sum_0() -> Result<i32, Exc> {
    return Ok(0);
}
pub unsafe fn sum_1(mut t: i32, mut u_1: i32, mut u_2: i32) -> Result<i32, Exc> {
    return Ok(((t) + (sum_2(u_1, u_2)?)));
}
pub unsafe fn sum_2(mut t: i32, mut u: i32) -> Result<i32, Exc> {
    return Ok(((t) + (sum_3(u)?)));
}
pub unsafe fn sum_3(mut t: i32) -> Result<i32, Exc> {
    return Ok(((t) + (sum_0()?)));
}
pub unsafe fn by_value_4() -> Result<i32, Exc> {
    let mut f: FnPtr<fn() -> Result<i32, Exc>> =
        FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
            unsafe {
                return Ok(sum_0()?);
            }
        });
    ();
    return Ok(f.call()?);
}
pub unsafe fn by_value_5(mut t_0: i32, mut t_1: i32, mut t_2: i32) -> Result<i32, Exc> {
    let mut f: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            let t_0: i32 = t_0;
            let t_1: i32 = t_1;
            let t_2: i32 = t_2;
        },
        || -> Result<i32, Exc> {
            return Ok(sum_1(t_0, t_1, t_2)?);
        }
    );
    {
        t_0 = 0;
        {
            t_1 = 0;
            t_2 = 0
        }
    };
    return Ok(f.call()?);
}
pub unsafe fn by_ref_6(mut t_0: i32, mut t_1: i32, mut t_2: i32) -> Result<i32, Exc> {
    let mut f: FnPtr<fn() -> Result<(), Exc>> = lambda!(
        {
            let t_0: *mut i32 = &mut t_0;
            let t_1: *mut i32 = &mut t_1;
            let t_2: *mut i32 = &mut t_2;
        },
        || -> Result<(), Exc> {
            {
                (*t_0) *= 2;
                {
                    (*t_1) *= 2;
                    (*t_2) *= 2
                }
            };
            Ok(())
        }
    );
    f.call()?;
    return Ok(sum_1(t_0, t_1, t_2)?);
}
pub unsafe fn init_pack_7(mut t_0: i32, mut t_1: i32, mut t_2: i32) -> Result<i32, Exc> {
    let mut f: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            let xs_0: i32 = ((t_0) + (1));
            let xs_1: i32 = ((t_1) + (1));
            let xs_2: i32 = ((t_2) + (1));
        },
        || -> Result<i32, Exc> {
            return Ok(sum_1(xs_0, xs_1, xs_2)?);
        }
    );
    return Ok(f.call()?);
}
pub unsafe fn implicit_8(mut t_0: i32, mut t_1: i32) -> Result<i32, Exc> {
    return Ok(lambda!(
        {
            let t_0: i32 = t_0;
            let t_1: i32 = t_1;
        },
        || -> Result<i32, Exc> {
            return Ok(sum_2(t_0, t_1)?);
        }
    )
    .call()?);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    assert!(((by_value_4()?) == (0)));
    assert!(((by_value_5(1, 2, 3,)?) == (6)));
    assert!(((by_ref_6(1, 2, 3,)?) == (12)));
    assert!(((init_pack_7(1, 2, 3,)?) == (9)));
    assert!(((implicit_8(4, 5,)?) == (9)));
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
