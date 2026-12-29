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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Tracer {
    pub id: i32,
}
impl Tracer {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i32) {
        (&raw mut (*this).id).write(id);
    }
}
impl Destructible for Tracer {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Tracer);
        libc::printf(c"~%d\n".as_ptr() as *const libc::c_char, ((*this).id));
    }
}
pub unsafe fn leave_loop_0(mut stop: i32) -> Result<i32, Exc> {
    let mut sum: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (6)) {
            'for_body: {
                object!(tracer, Tracer::constructor_1(i));
                match 'try_0: {
                    if ((i) == (1)) {
                        break 'for_body;
                    }
                    if ((i) == (stop)) {
                        break 'loop_;
                    }
                    if ((i) == (4)) {
                        return Ok(sum);
                    }
                    if ((i) == (2)) {
                        break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(i))));
                    }
                    sum += i;
                    Ok::<(), Exc>(())
                } {
                    Ok(()) => {}
                    Err(Exc::Int(__object)) => {
                        let mut e: i32 = (*__object.borrow());
                        sum += ((10) * (e));
                        if ((stop) == (((2) * (e)) + (1))) {
                            break 'loop_;
                        }
                        break 'for_body;
                    }
                    Err(__exc) => return Err(__exc),
                }
                sum += 100;
            }
            i.prefix_inc();
        }
    }
    return Ok(-sum);
}
pub unsafe fn leave_while_1() -> Result<i32, Exc> {
    let mut n: i32 = 0;
    'loop_: while true {
        match 'try_0: {
            let mut __do_while = true;
            'loop_: while __do_while || (((n) % (2)) != (0)) {
                __do_while = false;
                n.prefix_inc();
                if ((n) == (3)) {
                    break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(n))));
                }
            }
            if ((n) > (5)) {
                break 'loop_;
            }
            Ok::<(), Exc>(())
        } {
            Ok(()) => {}
            Err(Exc::Int(__object)) => {
                libc::printf(c"caught at %d\n".as_ptr() as *const libc::c_char, (n));
            }
            Err(__exc) => return Err(__exc),
        }
    }
    return Ok(n);
}
pub unsafe fn leave_switch_2(mut x: i32) -> Result<i32, Exc> {
    switch!(match x {
        __v if __v == 0 => {
            match 'try_0: {
                break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(x))));
                Ok::<(), Exc>(())
            } {
                Ok(()) => {}
                Err(Exc::Int(__object)) => {
                    break;
                }
                Err(__exc) => return Err(__exc),
            }
        }
        __v if __v == 1 => {
            match 'try_0: {
                libc::printf(c"one\n".as_ptr() as *const libc::c_char);
                Ok::<(), Exc>(())
            } {
                Ok(()) => {}
                Err(Exc::Int(__object)) => {
                    break;
                }
                Err(__exc) => return Err(__exc),
            }
        }
        __v if __v == 2 => {
            return Ok(2);
        }
        _ => {
            match 'try_0: {
                'switch: {
                    match { x } {
                        __v if __v == 3 => {
                            break 'switch;
                        }
                        _ => {
                            break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(x))));
                        }
                    }
                };
                return Ok(3);
                Ok::<(), Exc>(())
            } {
                Ok(()) => {}
                Err(Exc::Int(__object)) => {
                    let mut e: i32 = (*__object.borrow());
                    return Ok(-e);
                }
                Err(__exc) => return Err(__exc),
            }
        }
    });
    return Ok(0);
}
pub unsafe fn retry_3(mut times: i32) -> Result<i32, Exc> {
    let mut count: i32 = 0_i32;
    goto_block!({
        '__entry: {
            count = 0;
        }
        'again: {
            match 'try_0: {
                count.prefix_inc();
                if ((count) < (times)) {
                    break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(count))));
                }
                Ok::<(), Exc>(())
            } {
                Ok(()) => {}
                Err(Exc::Int(__object)) => {
                    goto!('again);
                }
                Err(__exc) => return Err(__exc),
            }
            return Ok(count);
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn function_try_block_4(mut x: i32) -> Result<i32, Exc> {
    match 'try_0: {
        if ((x) < (0)) {
            break 'try_0 Err(Exc::Int(Rc::new(RefCell::new(x))));
        }
        return Ok(x);
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            return Ok(-e);
        }
        Err(__exc) => return Err(__exc),
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn recurse_5(mut n: i32) -> Result<(), Exc> {
    object!(tracer, Tracer::constructor_1(n));
    if ((n) == (0)) {
        return Err(Exc::Char(Rc::new(RefCell::new(('x' as libc::c_char)))));
    }
    recurse_5(((n) - (1)))?;
    libc::printf(c"not reached\n".as_ptr() as *const libc::c_char);
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (leave_loop_0(3)?));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (leave_loop_0(5)?));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (leave_loop_0(9)?));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (leave_while_1()?));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                libc::printf(
                    c"%d\n".as_ptr() as *const libc::c_char,
                    (leave_switch_2(i)?),
                );
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (retry_3(3)?));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (function_try_block_4(1)?),
        (function_try_block_4(-2_i32)?),
    );
    match 'try_0: {
        object!(tracer, Tracer::constructor_1(10));
        propagate!(break 'try_0, recurse_5(2,));
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Char(__object)) => {
            libc::printf(c"caught\n".as_ptr() as *const libc::c_char);
        }
        Err(__exc) => return Err(__exc),
    }
    return Ok(0);
}
pub unsafe fn __cpp2rust_init_globals() {}
