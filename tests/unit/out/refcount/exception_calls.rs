#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn check_0(mut x: i32) -> Result<i32, Exc> {
    if (x == 0) {
        return Err(Exc::Int(Rc::new(RefCell::new(0))));
    }
    return Ok(x);
}
pub trait Shape {
    fn area(&mut self, side: i32) -> Result<i32, Exc>;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    CppRecord,
    VaArg,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(8)]
pub struct Square {}
impl Square {
    pub fn constructor_1(this: Ptr<Self>) {}
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Number {
    #[offset(0)]
    pub value: i32,
}
impl Number {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Number>>) {
        let other = other.const_cast();
        field!(this, value).write(other.with(|__s| __s.value));
    }
    pub fn operator_div(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Number>,
        other: LvalueRef<Const<Number>>,
    ) -> Result<(), Exc> {
        let this = this.const_cast();
        let other = other.const_cast();
        Number::constructor_1(
            __return.clone(),
            ({ this.with(|__s| __s.value) } / { ({ check_0(other.with(|__s| __s.value))? }) }),
        );
        return Ok(());
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<Number>>,
    ) -> Result<bool, Exc> {
        let this = this.const_cast();
        let other = other.const_cast();
        return Ok(({ this.with(|__s| __s.value) } < {
            ({ check_0(other.with(|__s| __s.value))? })
        }));
    }
    pub fn operator_call(this: LvalueRef<Self>, mut x: i32) -> Result<i32, Exc> {
        let this = this.as_pointer();
        return Ok((this.with(|__s| __s.value) + ({ check_0(x)? })));
    }
}
pub fn pick_1(x: LvalueRef<i32>) -> Result<LvalueRef<i32>, Exc> {
    let x = x.as_pointer();
    ({ check_0((x.read()))? });
    return Ok(LvalueRef::bind((x).clone()));
}
pub fn twice_2(mut x: i32) -> Result<i32, Exc> {
    return Ok((({ check_0(x)? }) * 2));
}
pub fn call_3(mut fn_: FnPtr<fn(i32) -> Result<i32, Exc>>, mut x: i32) -> Result<i32, Exc> {
    return Ok(({ fn_.call(x)? }));
}
pub fn print_4(mut x: i32) -> Result<i32, Exc> {
    _ = write!(libcc2rs::cout(), "arg {:}\n", x,);
    return Ok(x);
}
pub fn add_5(mut a: i32, mut b: i32, mut c: i32) -> Result<i32, Exc> {
    return Ok(((a + b) + c));
}
pub fn run_6(mut step: i32, x: i32) -> Result<(), Exc> {
    let x: Value<i32> = Rc::new(RefCell::new(x));
    object!(square, Square::constructor_1());
    let mut shape: PtrDyn<dyn Shape> = (square.as_pointer()).to_dyn::<dyn Shape>(|w| w);
    object!(number, Number::constructor_1(6));
    object!(mut numbers, (CxxVector<i32>), |numbers| {
        CxxVector::construct((numbers), ())
    });
    let count: Value<i32> = Rc::new(RefCell::new(0));
    let lambda: Value<FnPtr<fn(i32) -> Result<i32, Exc>>> = Rc::new(RefCell::new(lambda!(
        {
            let count: Ptr<i32> = count.as_pointer();
        },
        |mut x: i32| -> Result<i32, Exc> {
            count.with_mut(|__v| {
                __v.prefix_inc();
            });
            return Ok(({ check_0(x)? }));
        }
    )));
    match 'try_0: {
        'switch: {
            match { step } {
                __v if __v == 0 => {
                    _ = write!(
                        libcc2rs::cout(),
                        "{:}\n",
                        ({
                            propagate!(
                                break 'try_0,
                                (*shape.upgrade().deref_mut()).area({ (*x.borrow()) },)
                            )
                        }),
                    );
                    break 'switch;
                }
                __v if __v == 1 => {
                    {
                        temporary!(__tmp_1: Value<Number > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_0: Value<Number > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        _ = write!(
                            libcc2rs::cout(),
                            "{:}\n",
                            temporary!(
                                __tmp_0,
                                ({
                                    _ = temporary!(
                                        __tmp_1,
                                        Number::constructor_1(__tmp_1.as_pointer(), {
                                            (*x.borrow())
                                        })
                                    );
                                    propagate!(
                                        break 'try_0,
                                        Number::operator_div(
                                            LvalueRef::bind(number.as_pointer()),
                                            __tmp_0.as_pointer(),
                                            LvalueRef::bind(__tmp_1.as_pointer()),
                                        )
                                    )
                                })
                            )
                            .with(|__s| __s.value),
                        );
                    };
                    break 'switch;
                }
                __v if __v == 2 => {
                    {
                        temporary!(__tmp_2: Value<Number > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        _ = write!(
                            libcc2rs::cout(),
                            "{:}",
                            (({
                                _ = temporary!(
                                    __tmp_2,
                                    Number::constructor_1(__tmp_2.as_pointer(), { (*x.borrow()) })
                                );
                                propagate!(
                                    break 'try_0,
                                    Number::operator_lt(
                                        LvalueRef::bind(number.as_pointer()),
                                        LvalueRef::bind(__tmp_2.as_pointer()),
                                    )
                                )
                            }) as u8),
                        );
                        _ = write!(
                            libcc2rs::cout(),
                            "{:}\n",
                            propagate!(
                                break 'try_0,
                                Number::operator_call(LvalueRef::bind(number.as_pointer()), {
                                    (*x.borrow())
                                },)
                            ),
                        );
                    };
                    break 'switch;
                }
                __v if __v == 3 => {
                    ({ propagate!(break 'try_0, pick_1(LvalueRef::bind(x.as_pointer()),)) })
                        .as_pointer()
                        .write(7);
                    _ = write!(libcc2rs::cout(), "{:}\n", (*x.borrow()),);
                    break 'switch;
                }
                __v if __v == 4 => {
                    _ = write!(
                        libcc2rs::cout(),
                        "{:}",
                        ({ propagate!(break 'try_0, twice_2({ (*x.borrow()) },)) }),
                    );
                    _ = write!(
                        libcc2rs::cout(),
                        "{:}",
                        ({
                            propagate!(
                                break 'try_0,
                                call_3(FnPtr::<fn(i32) -> Result<i32, Exc>>::new(check_0), {
                                    (*x.borrow())
                                },)
                            )
                        }),
                    );
                    _ = write!(
                        libcc2rs::cout(),
                        "{:}\n",
                        ({
                            propagate!(
                                break 'try_0,
                                call_3((FnPtr::<fn(i32) -> Result<i32, Exc>>::new(twice_2)), {
                                    (*x.borrow())
                                },)
                            )
                        }),
                    );
                    break 'switch;
                }
                __v if __v == 5 => {
                    _ = write!(
                        libcc2rs::cout(),
                        "{:}",
                        ({ propagate!(break 'try_0, (*lambda.borrow()).call(1,)) }),
                    );
                    _ = write!(
                        libcc2rs::cout(),
                        "{:}\n",
                        ({ propagate!(break 'try_0, (*lambda.borrow()).call({ (*x.borrow()) },)) }),
                    );
                    break 'switch;
                }
                __v if __v == 6 => {
                    _ = write!(
                        libcc2rs::cout(),
                        "{:}\n",
                        ({
                            propagate!(
                                break 'try_0,
                                add_5(
                                    ({ propagate!(break 'try_0, print_4(1,)) }),
                                    ({ propagate!(break 'try_0, check_0({ (*x.borrow()) },)) }),
                                    ({ propagate!(break 'try_0, print_4(3,)) }),
                                )
                            )
                        }),
                    );
                    break 'switch;
                }
                __v if __v == 7 => {
                    if (({ propagate!(break 'try_0, check_0(1,)) }) != 0)
                        && (({ propagate!(break 'try_0, check_0({ (*x.borrow()) },)) }) != 0)
                    {
                        _ = write!(libcc2rs::cout(), "true\n",);
                    }
                    break 'switch;
                }
                __v if __v == 8 => {
                    CxxVector::push_back(
                        (&mut numbers),
                        ({ propagate!(break 'try_0, check_0(1,)) }),
                    );
                    CxxVector::push_back(
                        (&mut numbers),
                        ({ propagate!(break 'try_0, check_0({ (*x.borrow()) },)) }),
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
                libcc2rs::cout(),
                "caught {:}{:}\n",
                (*count.borrow()),
                (numbers).size(),
            );
        }
        Err(__exc) => return Err(__exc),
    }
    Ok(())
}
pub fn greater_7(mut a: i32, mut b: i32) -> Result<bool, Exc> {
    return Ok((({ check_0(a)? }) > ({ check_0(b)? })));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Less {}
impl Less {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut a: i32,
        mut b: i32,
    ) -> Result<bool, Exc> {
        let this = this.const_cast();
        return Ok((({ check_0(a)? }) < ({ check_0(b)? })));
    }
}
pub fn is_one_8(mut x: i32) -> Result<bool, Exc> {
    return Ok((({ check_0(x)? }) == 1));
}
pub fn compare_9(mut a: AnyPtr, mut b: AnyPtr) -> Result<i32, Exc> {
    return Ok(
        ({ ({ check_0((a.reinterpret_cast::<i32>().read()))? }) } - {
            ({ check_0((b.reinterpret_cast::<i32>().read()))? })
        }),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    {
        let mut step: i32 = 0;
        'loop_: while (step < 9) {
            'for_body: {
                ({ run_6(step, 2)? });
                ({ run_6(step, 0)? });
            }
            step.prefix_inc();
        }
    }
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([2, 3, 1,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    stable_sort(
        ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(
            FnPtr::<fn(i32, i32) -> Result<bool, Exc>>::new(greater_7),
        )))
        .as_pointer())
        .bind_parameter_object(),
    )?;
    _ = write!(
        libcc2rs::cout(),
        "{:}{:}{:}\n",
        ((v).element((0_usize)).read()),
        ((v).element((1_usize)).read()),
        ((v).element((2_usize)).read()),
    );
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([2, 3, 1])));
    libcc2rs::c_qsort(
        ((a.decay()).to_any()),
        (3_usize),
        (::std::mem::size_of::<i32>()),
        (FnPtr::<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>::new(compare_9)),
    )?;
    _ = write!(
        libcc2rs::cout(),
        "{:}{:}{:}\n",
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize],
        (*a.borrow())[(2) as usize],
    );
    let mut sort: FnPtr<
        fn(AnyPtr, usize, usize, FnPtr<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>) -> Result<(), Exc>,
    > = FnPtr::<
        fn(AnyPtr, usize, usize, FnPtr<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>) -> Result<(), Exc>,
    >::new(c_qsort);
    match 'try_0: {
        (*a.borrow_mut())[(0) as usize] = 0;
        ({
            propagate!(
                break 'try_0,
                sort.call(
                    (a.decay()).to_any(),
                    3_usize,
                    ::std::mem::size_of::<i32>(),
                    FnPtr::<fn(AnyPtr, AnyPtr) -> Result<i32, Exc>>::new(compare_9),
                )
            )
        });
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            _ = write!(libcc2rs::cout(), "sort {:}\n", e,);
        }
        Err(__exc) => return Err(__exc),
    }
    match 'try_0: {
        (v).element((0_usize)).write(0);
        propagate!(
            break 'try_0,
            stable_sort(
                ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(
                    FnPtr::<fn(i32, i32) -> Result<bool, Exc>>::new(greater_7)
                )))
                .as_pointer())
                .bind_parameter_object()
            )
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            _ = write!(libcc2rs::cout(), "stable_sort {:}\n", e,);
        }
        Err(__exc) => return Err(__exc),
    }
    match 'try_0: {
        propagate!(
            break 'try_0,
            stable_sort(
                ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(<Less>::default()))).as_pointer()).bind_parameter_object()
            )
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            _ = write!(libcc2rs::cout(), "stable_sort {:}\n", e,);
        }
        Err(__exc) => return Err(__exc),
    }
    object!(mut w, (CxxVector<i32>), |w| CxxVector::construct(
        (w),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 1, 0, 1,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    match 'try_0: {
        _ = propagate!(
            break 'try_0,
            CxxVector::erase_if(
                (&mut w),
                ((Rc::new(RefCell::new(FnPtr::<fn(i32) -> Result<bool, Exc>>::new(
                    is_one_8
                ))))
                .as_pointer())
                .bind_parameter_object()
            )
        );
        Ok::<(), Exc>(())
    } {
        Ok(()) => {}
        Err(Exc::Int(__object)) => {
            let mut e: i32 = (*__object.borrow());
            _ = write!(
                libcc2rs::cout(),
                "erase_if {:}{:}{:}\n",
                e,
                (w).size(),
                ((w).element((0_usize)).read()),
            );
        }
        Err(__exc) => return Err(__exc),
    }
    return Ok(0);
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for Less {
    type InvocableResult = bool;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> Result<bool, Exc> {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        Ok(({
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                (args_1.read()),
                (args_2.read()),
            )?
        }))
    }
}
impl Shape for Square {
    fn area(&mut self, mut side: i32) -> Result<i32, Exc> {
        return Ok((({ check_0(side)? }) * side));
    }
}
pub fn __cpp2rust_init_globals() {}
