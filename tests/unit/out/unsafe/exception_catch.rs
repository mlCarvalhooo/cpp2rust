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
pub unsafe fn throw_kind_0(mut kind: i32) -> Result<(), Exc> {
    'switch: {
        match { kind } {
            __v if __v == 0 => {
                return Err(Exc::Int(Rc::new(RefCell::new(1))));
            }
            __v if __v == 1 => {
                return Err(Exc::Long(Rc::new(RefCell::new(2_i64))));
            }
            __v if __v == 2 => {
                return Err(Exc::LongLong(Rc::new(RefCell::new(3_i64))));
            }
            __v if __v == 3 => {
                return Err(Exc::Char(Rc::new(RefCell::new(('c' as libc::c_char)))));
            }
            __v if __v == 4 => {
                return Err(Exc::Bool(Rc::new(RefCell::new(true))));
            }
            __v if __v == 5 => {
                return Err(Exc::Float(Rc::new(RefCell::new(1.5_f32))));
            }
            _ => {
                return Err(Exc::Double(Rc::new(RefCell::new(2.5_f64))));
            }
        }
    };
    Ok(())
}
pub unsafe fn catch_kind_1(mut kind: i32) -> Result<(), Exc> {
    match 'try_0: {
        propagate!(break 'try_0, throw_kind_0(kind,));
        libc::printf(c"not reached\n".as_ptr() as *const libc::c_char);
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            libc::printf(c"int %d\n".as_ptr() as *const libc::c_char, (e));
        }
        Err(Exc::Long(__object)) => {
            let e: *const i64 = __object.as_ptr();
            libc::printf(c"long %ld\n".as_ptr() as *const libc::c_char, (*e));
        }
        Err(Exc::LongLong(__object)) => {
            let mut e: i64 = (*__object.borrow());
            libc::printf(c"long long %lld\n".as_ptr() as *const libc::c_char, (e));
        }
        Err(Exc::Char(__object)) => {
            let e: *mut libc::c_char = __object.as_ptr();
            libc::printf(c"char %c\n".as_ptr() as *const libc::c_char, ((*e) as i32));
        }
        Err(Exc::Bool(__object)) => {
            libc::printf(c"bool\n".as_ptr() as *const libc::c_char);
        }
        Err(Exc::Float(__object)) => {
            let mut e: f32 = (*__object.borrow());
            libc::printf(c"float %f\n".as_ptr() as *const libc::c_char, (e as f64));
        }
        Err(__exc) => {
            libc::printf(c"other\n".as_ptr() as *const libc::c_char);
        }
    }
    Ok(())
}
pub unsafe fn catch_alias_2() -> Result<(), Exc> {
    let mut size: usize = 5_usize;
    match 'try_0: {
        break 'try_0 Err(Exc::UnsignedLong(Rc::new(RefCell::new((size as u64)))));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::UnsignedLong(__object)) => {
            let mut e: u64 = (*__object.borrow());
            libc::printf(c"unsigned long %lu\n".as_ptr() as *const libc::c_char, (e));
        }
        Err(__exc) => return Err(__exc),
    }
    Ok(())
}
pub unsafe fn rethrow_3() -> Result<(), Exc> {
    match 'try_0: {
        match 'try_1: {
            match 'try_2: {
                break 'try_2 Err(Exc::Int(Rc::new(RefCell::new(1))));
                Ok::<(), Exc>(())
            } {
                Ok(()) => {}
                Err(Exc::Int(__object)) => {
                    let e: *mut i32 = __object.as_ptr();
                    (*e) += 10;
                    break 'try_1 Err(Exc::Int(__object.clone()));
                }
                Err(__exc) => break 'try_1 Err(__exc),
            }
            Ok::<(), Exc>(())
        } {
            Ok(()) => {}
            Err(Exc::Int(__object)) => {
                let mut e: i32 = (*__object.borrow());
                e += 100;
                break 'try_0 Err(Exc::Int(__object.clone()));
            }
            Err(__exc) => break 'try_0 Err(__exc),
        }
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            libc::printf(c"rethrown %d\n".as_ptr() as *const libc::c_char, (e));
        }
        Err(__exc) => return Err(__exc),
    }
    Ok(())
}
pub unsafe fn throw_in_handler_4() -> Result<i32, Exc> {
    match 'try_0: {
        match 'try_1: {
            break 'try_1 Err(Exc::Int(Rc::new(RefCell::new(1))));
            Ok::<(), Exc>(())
        } {
            Ok(()) => {}
            Err(Exc::Int(__object)) => {
                let mut e: i32 = (*__object.borrow());
                break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(((e) + (1))))));
            }
            Err(__exc) => {
                return Ok(0);
            }
        }
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            return Ok(e);
        }
        Err(__exc) => return Err(__exc),
    }
    return Ok(-1_i32);
}
pub unsafe fn positive_5(mut x: i32) -> Result<i32, Exc> {
    return Ok(if ((x) > (0)) {
        x
    } else {
        return Err(Exc::Int(Rc::new(RefCell::new(x))));
    });
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    {
        let mut kind: i32 = 0;
        'loop_: while ((kind) < (7)) {
            'for_body: {
                catch_kind_1(kind)?;
            }
            kind.prefix_inc();
        }
    }
    catch_alias_2()?;
    rethrow_3()?;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (throw_in_handler_4()?),
    );
    match 'try_0: {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (propagate!(break 'try_0, positive_5(3,))),
        );
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (propagate!(break 'try_0, positive_5(-3_i32,))),
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            libc::printf(c"not positive: %d\n".as_ptr() as *const libc::c_char, (e));
        }
        Err(__exc) => return Err(__exc),
    }
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
