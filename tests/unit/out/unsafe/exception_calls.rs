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
pub unsafe fn check_0(mut x: i32) -> Result<i32, Exc> {
    if ((x) == (0)) {
        return Err(Exc::Int(Rc::new(RefCell::new(0))));
    }
    return Ok(x);
}
pub unsafe trait Shape {
    unsafe fn area(&mut self, side: i32) -> Result<i32, Exc>;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct Square {
    __empty: u8,
}
impl Square {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Number {
    pub value: i32,
}
impl Number {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<Number>>) {
        let other = (other.as_ptr() as *const Number);
        (&raw mut (*this).value).write((*other).value);
    }
    pub unsafe fn operator_div(
        this: LvalueRef<Const<Self>>,
        __return: *mut Number,
        other: LvalueRef<Const<Number>>,
    ) -> Result<(), Exc> {
        let this = (this.as_ptr() as *const Number);
        let other = (other.as_ptr() as *const Number);
        Number::constructor_1(__return, (((*this).value) / (check_0((*other).value)?)));
        return Ok(());
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<Number>>,
    ) -> Result<bool, Exc> {
        let this = (this.as_ptr() as *const Number);
        let other = (other.as_ptr() as *const Number);
        return Ok((((*this).value) < (check_0((*other).value)?)));
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>, mut x: i32) -> Result<i32, Exc> {
        let this = (this.as_ptr() as *mut Number);
        return Ok((((*this).value) + (check_0(x)?)));
    }
}
pub unsafe fn pick_1(x: LvalueRef<i32>) -> Result<LvalueRef<i32>, Exc> {
    let x = (x.as_ptr() as *mut i32);
    check_0((*x))?;
    return Ok(LvalueRef::bind(x));
}
pub unsafe fn twice_2(mut x: i32) -> Result<i32, Exc> {
    return Ok(((check_0(x)?) * (2)));
}
pub unsafe fn call_3(
    mut fn_: Option<unsafe fn(i32) -> Result<i32, Exc>>,
    mut x: i32,
) -> Result<i32, Exc> {
    return Ok((fn_).unwrap()(x)?);
}
pub unsafe fn print_4(mut x: i32) -> Result<i32, Exc> {
    _ = write!((*libcc2rs::cout_unsafe()), "arg {:}\n", x,);
    return Ok(x);
}
pub unsafe fn add_5(mut a: i32, mut b: i32, mut c: i32) -> Result<i32, Exc> {
    return Ok((((a) + (b)) + (c)));
}
pub unsafe fn run_6(mut step: i32, mut x: i32) -> Result<(), Exc> {
    object!(square, Square::constructor_1());
    let mut shape: *mut dyn Shape = (&mut square as *mut Square);
    object!(number, Number::constructor_1(6));
    object!(numbers, (CxxVector<i32>), |numbers| Constructor::construct(
        (numbers),
        ()
    ));
    let mut count: i32 = 0;
    let mut lambda: FnPtr<fn(i32) -> Result<i32, Exc>> = lambda!(
        {
            let count: *mut i32 = &mut count;
        },
        |mut x: i32| -> Result<i32, Exc> {
            (*count).prefix_inc();
            return Ok(check_0(x)?);
        }
    );
    match 'try_0: {
        'switch: {
            match { step } {
                __v if __v == 0 => {
                    _ = write!(
                        (*libcc2rs::cout_unsafe()),
                        "{:}\n",
                        propagate!(break 'try_0, (*shape).area(x,)),
                    );
                    break 'switch;
                }
                __v if __v == 1 => {
                    {
                        temporary!(__tmp_1: Number = ZeroInitialization::zero_init());
                        temporary!(__tmp_0: Number = ZeroInitialization::zero_init());
                        _ = write!(
                            (*libcc2rs::cout_unsafe()),
                            "{:}\n",
                            (*temporary!(
                                __tmp_0,
                                ({
                                    _ = temporary!(
                                        __tmp_1,
                                        Number::constructor_1(&raw mut __tmp_1, x)
                                    );
                                    propagate!(
                                        break 'try_0,
                                        Number::operator_div(
                                            LvalueRef::bind(&raw const number),
                                            &raw mut __tmp_0,
                                            LvalueRef::bind(&mut __tmp_1),
                                        )
                                    )
                                })
                            ))
                            .value,
                        );
                    };
                    break 'switch;
                }
                __v if __v == 2 => {
                    {
                        temporary!(__tmp_2: Number = ZeroInitialization::zero_init());
                        _ = write!(
                            (*libcc2rs::cout_unsafe()),
                            "{:}",
                            (({
                                _ = temporary!(__tmp_2, Number::constructor_1(&raw mut __tmp_2, x));
                                propagate!(
                                    break 'try_0,
                                    Number::operator_lt(
                                        LvalueRef::bind(&raw const number),
                                        LvalueRef::bind(&mut __tmp_2),
                                    )
                                )
                            }) as u8),
                        );
                        _ = write!(
                            (*libcc2rs::cout_unsafe()),
                            "{:}\n",
                            propagate!(
                                break 'try_0,
                                Number::operator_call(LvalueRef::bind(&raw mut number), x,)
                            ),
                        );
                    };
                    break 'switch;
                }
                __v if __v == 3 => {
                    (*((propagate!(break 'try_0, pick_1(LvalueRef::bind(&mut x),))).as_ptr()
                        as *mut i32)) = 7;
                    _ = write!((*libcc2rs::cout_unsafe()), "{:}\n", x,);
                    break 'switch;
                }
                __v if __v == 4 => {
                    _ = write!(
                        (*libcc2rs::cout_unsafe()),
                        "{:}",
                        propagate!(break 'try_0, twice_2(x,)),
                    );
                    _ = write!(
                        (*libcc2rs::cout_unsafe()),
                        "{:}",
                        propagate!(
                            break 'try_0,
                            call_3(Some(check_0 as unsafe fn(i32) -> Result<i32, Exc>), x,)
                        ),
                    );
                    _ = write!(
                        (*libcc2rs::cout_unsafe()),
                        "{:}\n",
                        propagate!(
                            break 'try_0,
                            call_3((Some(twice_2 as unsafe fn(i32) -> Result<i32, Exc>)), x,)
                        ),
                    );
                    break 'switch;
                }
                __v if __v == 5 => {
                    _ = write!(
                        (*libcc2rs::cout_unsafe()),
                        "{:}",
                        propagate!(break 'try_0, lambda.call(1,)),
                    );
                    _ = write!(
                        (*libcc2rs::cout_unsafe()),
                        "{:}\n",
                        propagate!(break 'try_0, lambda.call(x,)),
                    );
                    break 'switch;
                }
                __v if __v == 6 => {
                    _ = write!(
                        (*libcc2rs::cout_unsafe()),
                        "{:}\n",
                        ({
                            let _a: i32 = propagate!(break 'try_0, print_4(1,));
                            let _b: i32 = propagate!(break 'try_0, check_0(x,));
                            let _c: i32 = propagate!(break 'try_0, print_4(3,));
                            propagate!(break 'try_0, add_5(_a, _b, _c,))
                        }),
                    );
                    break 'switch;
                }
                __v if __v == 7 => {
                    if (propagate!(break 'try_0, check_0(1,)) != 0)
                        && (propagate!(break 'try_0, check_0(x,)) != 0)
                    {
                        _ = write!((*libcc2rs::cout_unsafe()), "true\n",);
                    }
                    break 'switch;
                }
                __v if __v == 8 => {
                    CxxVector::push_back(
                        (&mut numbers).bind_lvalue(),
                        (propagate!(break 'try_0, check_0(1,))),
                    );
                    CxxVector::push_back(
                        (&mut numbers).bind_lvalue(),
                        (propagate!(break 'try_0, check_0(x,))),
                    );
                    break 'switch;
                }
                _ => {}
            }
        };
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            _ = write!(
                (*libcc2rs::cout_unsafe()),
                "caught {:}{:}\n",
                count,
                (numbers).size(),
            );
        }
        Err(__exc) => return Err(__exc),
    }
    Ok(())
}
pub unsafe fn greater_7(mut a: i32, mut b: i32) -> Result<bool, Exc> {
    return Ok(((check_0(a)?) > (check_0(b)?)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Less {
    __empty: u8,
}
impl Less {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut a: i32,
        mut b: i32,
    ) -> Result<bool, Exc> {
        let this = (this.as_ptr() as *const Less);
        return Ok(((check_0(a)?) < (check_0(b)?)));
    }
}
pub unsafe fn is_one_8(mut x: i32) -> Result<bool, Exc> {
    return Ok(((check_0(x)?) == (1)));
}
pub unsafe fn compare_9(
    mut a: *const ::libc::c_void,
    mut b: *const ::libc::c_void,
) -> Result<i32, Exc> {
    return Ok(((check_0((*(a as *const i32)))?) - (check_0((*(b as *const i32)))?)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    {
        let mut step: i32 = 0;
        'loop_: while ((step) < (9)) {
            'for_body: {
                run_6(step, 2)?;
                run_6(step, 0)?;
            }
            step.prefix_inc();
        }
    }
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([2, 3, 1,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    stable_sort(
        (&mut ((v).begin())).bind_parameter_object(),
        (&mut ((v).end())).bind_parameter_object(),
        (&mut (Some(greater_7 as unsafe fn(i32, i32) -> Result<bool, Exc>)))
            .bind_parameter_object(),
    )?;
    _ = write!(
        (*libcc2rs::cout_unsafe()),
        "{:}{:}{:}\n",
        (*(v).element((0_usize))),
        (*(v).element((1_usize))),
        (*(v).element((2_usize))),
    );
    let mut a: [i32; 3] = [2, 3, 1];
    c_qsort(
        (a.as_mut_ptr() as *mut ::libc::c_void),
        (3_usize),
        (::std::mem::size_of::<i32>()),
        (Some(
            compare_9
                as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> Result<i32, Exc>,
        )),
    )?;
    _ = write!(
        (*libcc2rs::cout_unsafe()),
        "{:}{:}{:}\n",
        a[(0) as usize],
        a[(1) as usize],
        a[(2) as usize],
    );
    let mut sort: Option<
        unsafe fn(
            *mut ::libc::c_void,
            usize,
            usize,
            Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> Result<i32, Exc>>,
        ) -> Result<(), Exc>,
    > = Some(
        c_qsort
            as unsafe fn(
                *mut ::libc::c_void,
                usize,
                usize,
                Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> Result<i32, Exc>>,
            ) -> Result<(), Exc>,
    );
    match 'try_0: {
        a[(0) as usize] = 0;
        propagate!(
            break 'try_0,
            (sort).unwrap()(
                (a.as_mut_ptr() as *mut ::libc::c_void),
                3_usize,
                ::std::mem::size_of::<i32>(),
                Some(
                    compare_9
                        as unsafe fn(
                            *const ::libc::c_void,
                            *const ::libc::c_void,
                        ) -> Result<i32, Exc>
                ),
            )
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            _ = write!((*libcc2rs::cout_unsafe()), "sort {:}\n", e,);
        }
        Err(__exc) => return Err(__exc),
    }
    match 'try_0: {
        (*(v).element((0_usize))) = 0;
        propagate!(
            break 'try_0,
            stable_sort(
                (&mut ((v).begin())).bind_parameter_object(),
                (&mut ((v).end())).bind_parameter_object(),
                (&mut (Some(greater_7 as unsafe fn(i32, i32) -> Result<bool, Exc>)))
                    .bind_parameter_object()
            )
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            _ = write!((*libcc2rs::cout_unsafe()), "stable_sort {:}\n", e,);
        }
        Err(__exc) => return Err(__exc),
    }
    match 'try_0: {
        propagate!(
            break 'try_0,
            stable_sort(
                (&mut ((v).begin())).bind_parameter_object(),
                (&mut ((v).end())).bind_parameter_object(),
                (&mut (<Less>::default())).bind_parameter_object()
            )
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            _ = write!((*libcc2rs::cout_unsafe()), "stable_sort {:}\n", e,);
        }
        Err(__exc) => return Err(__exc),
    }
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 1, 0, 1,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    match 'try_0: {
        _ = propagate!(
            break 'try_0,
            CxxVector::erase_if(
                (&mut w).bind_lvalue(),
                (&mut (Some(is_one_8 as unsafe fn(i32) -> Result<bool, Exc>)))
                    .bind_parameter_object()
            )
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            _ = write!(
                (*libcc2rs::cout_unsafe()),
                "erase_if {:}{:}{:}\n",
                e,
                (w).size(),
                (*(w).element((0_usize))),
            );
        }
        Err(__exc) => return Err(__exc),
    }
    return Ok(0);
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for Less {
    type InvocableResult = bool;
    unsafe fn invoke(
        f: LvalueRef<Self>,
        __args: (LvalueRef<i32>, LvalueRef<i32>),
    ) -> Result<bool, Exc> {
        let (args_1, args_2) = __args;
        let f = (f.as_ptr() as *mut Self);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        Ok(Self::operator_call(
            LvalueRef::bind(&raw const (*f)),
            (*args_1),
            (*args_2),
        )?)
    }
}
unsafe impl Shape for Square {
    unsafe fn area(&mut self, side: i32) -> Result<i32, Exc> {
        return Ok(((check_0(side)?) * (side)));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
