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
pub static mut copyCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct HasConstexprCtor {
    pub m: i32,
}
impl HasConstexprCtor {
    pub unsafe fn reset() -> Result<(), Exc> {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) = 0;
        Ok(())
    }
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).m).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<HasConstexprCtor>>) {
        let o = (o.as_ptr() as *const HasConstexprCtor);
        (&raw mut (*this).m).write((*o).m);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)).prefix_inc();
    }
}
pub static mut ctorCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copyCount_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut dtorCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut useCount_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct LifetimeTracked {
    pub uses: i32,
}
impl LifetimeTracked {
    pub unsafe fn reset() -> Result<(), Exc> {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3)) = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4))
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2))
        };
        Ok(())
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<LifetimeTracked>>) {
        let _a0 = (_a0.as_ptr() as *const LifetimeTracked);
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)).prefix_inc();
    }
    pub unsafe fn use_(this: LvalueRef<Const<Self>>) -> Result<(), Exc> {
        let this = (this.as_ptr() as *const LifetimeTracked);
        (*(&raw const (*this).uses).cast_mut()).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)).prefix_inc();
        Ok(())
    }
}
impl Destructible for LifetimeTracked {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut LifetimeTracked);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3)).prefix_inc();
    }
}
pub unsafe fn test_5() -> Result<(), Exc> {
    HasConstexprCtor::reset()?;
    let mut arr: [HasConstexprCtor; 2] = ZeroInitialization::zero_init();
    {
        HasConstexprCtor::constructor_1(&raw mut (*&raw mut arr)[0], 3);
        HasConstexprCtor::constructor_1(&raw mut (*&raw mut arr)[1], 4);
    };
    let mut f: FnPtr<fn() -> Result<i32, Exc>> =
        FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
            unsafe {
                return Ok(({
                    let mut __v: [HasConstexprCtor; 2] = ZeroInitialization::zero_init();
                    {
                        HasConstexprCtor::constructor_1(&raw mut (*&raw mut __v)[0], 3);
                        HasConstexprCtor::constructor_1(&raw mut (*&raw mut __v)[1], 4);
                    };
                    __v
                })[(1) as usize]
                    .m);
            }
        });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((f.call()?) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    Ok(())
}
pub unsafe fn test_6() -> Result<(), Exc> {
    HasConstexprCtor::reset()?;
    object!(k, HasConstexprCtor::constructor_1(5));
    let mut f: FnPtr<fn() -> Result<i32, Exc>> =
        FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
            unsafe {
                return Ok(({
                    let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                    HasConstexprCtor::constructor_1(&raw mut __v, 5);
                    __v
                })
                .m);
            }
        });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((f.call()?) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    Ok(())
}
pub unsafe fn test_7() -> Result<(), Exc> {
    HasConstexprCtor::reset()?;
    object!(k1, HasConstexprCtor::constructor_1(7));
    object!(k2, HasConstexprCtor::constructor_1(9));
    let mut f: FnPtr<fn(bool) -> Result<i32, Exc>> =
        FnPtr::<fn(bool) -> Result<i32, Exc>>::new(|mut b: bool| -> Result<i32, Exc> {
            unsafe {
                return Ok((if b {
                    ({
                        let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                        HasConstexprCtor::constructor_1(&raw mut __v, 7);
                        __v
                    })
                } else {
                    ({
                        let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                        HasConstexprCtor::constructor_1(&raw mut __v, 9);
                        __v
                    })
                })
                .m);
            }
        });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((f.call(true,)?) == (7)));
    assert!(((f.call(false,)?) == (9)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    Ok(())
}
pub static mut left_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn test_9() -> Result<(), Exc> {
    HasConstexprCtor::reset()?;
    object!(k, HasConstexprCtor::constructor_1(5));
    let mut f: FnPtr<fn() -> Result<i32, Exc>> =
        FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
            unsafe {
                return Ok({
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)).prefix_inc();
                    ({
                        let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                        HasConstexprCtor::constructor_1(&raw mut __v, 5);
                        __v
                    })
                }
                .m);
            }
        });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)) == (0)));
    assert!(((f.call()?) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    Ok(())
}
pub static mut derived_calls_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe trait p4_1_pure_virtual_without_definition_HasPureVirtual {
    unsafe fn f(&mut self) -> Result<(), Exc>;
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
pub struct p4_1_pure_virtual_without_definition_OverridesPureVirtual {
    __empty: u8,
}
impl p4_1_pure_virtual_without_definition_OverridesPureVirtual {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
    }
}
pub unsafe fn test_11() -> Result<(), Exc> {
    object!(
        d,
        p4_1_pure_virtual_without_definition_OverridesPureVirtual::constructor_1()
    );
    let mut p: *mut dyn p4_1_pure_virtual_without_definition_HasPureVirtual =
        (&mut d as *mut p4_1_pure_virtual_without_definition_OverridesPureVirtual);
    (*p).f()?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_10)) == (1)));
    Ok(())
}
pub static mut global_12: std::cell::LazyCell<LifetimeTracked> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: LifetimeTracked = {
                let mut __v: LifetimeTracked = ZeroInitialization::zero_init();
                LifetimeTracked::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut global_12),
                ))
            });
            __static
        }
    });
pub unsafe fn test_13() -> Result<(), Exc> {
    LifetimeTracked::reset()?;
    let r: *mut LifetimeTracked = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_12));
    let mut f: FnPtr<fn() -> Result<(), Exc>> =
        FnPtr::<fn() -> Result<(), Exc>>::new(|| -> Result<(), Exc> {
            unsafe {
                LifetimeTracked::use_(LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut global_12)),
                ))?;
                Ok(())
            }
        });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    f.call()?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut global_12)).uses) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    Ok(())
}
pub unsafe fn test_14() -> Result<(), Exc> {
    LifetimeTracked::reset()?;
    object!(t, LifetimeTracked::constructor_1());
    let r: *mut LifetimeTracked = &mut t;
    let mut f: FnPtr<fn() -> Result<(), Exc>> = lambda!(
        {
            #[copy_constructor(LifetimeTracked::constructor_2)]
            let r: LifetimeTracked = {
                let mut __v: LifetimeTracked = ZeroInitialization::zero_init();
                LifetimeTracked::constructor_2(&raw mut __v, LvalueRef::bind(r));
                __v
            };
        },
        || -> Result<(), Exc> {
            LifetimeTracked::use_(LvalueRef::bind(&raw const r))?;
            Ok(())
        }
    );
    let _dtor_f = DestroyGuard::new(&raw mut f);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (1)));
    f.call()?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (1)));
    assert!(((t.uses) == (0)));
    Ok(())
}
pub unsafe fn test_15() -> Result<(), Exc> {
    let n: i32 = 5;
    let mut f: FnPtr<fn() -> Result<*const i32, Exc>> = lambda!(
        {
            let n: i32 = n;
        },
        || -> Result<*const i32, Exc> {
            return Ok((&n as *const i32));
        }
    );
    assert!(((f.call()?) != (&n as *const i32)));
    assert!(((*f.call()?) == (5)));
    Ok(())
}
pub unsafe fn test_16() -> Result<(), Exc> {
    HasConstexprCtor::reset()?;
    object!(k, HasConstexprCtor::constructor_1(5));
    let mut f: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            #[copy_constructor(HasConstexprCtor::constructor_2)]
            let k: HasConstexprCtor = {
                let mut __v: HasConstexprCtor = ZeroInitialization::zero_init();
                HasConstexprCtor::constructor_2(&raw mut __v, LvalueRef::bind(&k));
                __v
            };
        },
        || -> Result<i32, Exc> {
            object!(c, HasConstexprCtor::constructor_2(LvalueRef::bind(&k)));
            return Ok(c.m);
        }
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (1)));
    assert!(((f.call()?) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (2)));
    Ok(())
}
pub unsafe fn test_17() -> Result<(), Exc> {
    let n: i32 = 5;
    let mut f: FnPtr<fn() -> Result<i32, Exc>> =
        FnPtr::<fn() -> Result<i32, Exc>>::new(|| -> Result<i32, Exc> {
            unsafe {
                return Ok((5));
            }
        });
    assert!(((f.call()?) == (5)));
    Ok(())
}
pub static mut copies_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    pub value: i32,
    pub scratch: i32,
}
impl p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
        (&raw mut (*this).scratch).write(0);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        o: LvalueRef<Const<p5_2_mutable_subobject_is_odr_used_HasMutableMember>>,
    ) {
        let o = (o.as_ptr() as *const p5_2_mutable_subobject_is_odr_used_HasMutableMember);
        (&raw mut (*this).value).write((*o).value);
        (&raw mut (*this).scratch).write((*o).scratch);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)).prefix_inc();
    }
}
pub unsafe fn test_19() -> Result<(), Exc> {
    object!(
        k,
        p5_2_mutable_subobject_is_odr_used_HasMutableMember::constructor_1(5)
    );
    let mut f: FnPtr<fn() -> Result<i32, Exc>> = lambda!(
        {
            #[copy_constructor(p5_2_mutable_subobject_is_odr_used_HasMutableMember::constructor_2)]
            let k: p5_2_mutable_subobject_is_odr_used_HasMutableMember = {
                let mut __v: p5_2_mutable_subobject_is_odr_used_HasMutableMember =
                    ZeroInitialization::zero_init();
                p5_2_mutable_subobject_is_odr_used_HasMutableMember::constructor_2(
                    &raw mut __v,
                    LvalueRef::bind(&k),
                );
                __v
            };
        },
        || -> Result<i32, Exc> {
            return Ok(k.value);
        }
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (1)));
    assert!(((f.call()?) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (1)));
    Ok(())
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
    pub a: LifetimeTracked,
    pub b: LifetimeTracked,
}
impl p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p6_unevaluated_binding_needs_no_capture_HasTwoMembers>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p6_unevaluated_binding_needs_no_capture_HasTwoMembers);
        LifetimeTracked::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        LifetimeTracked::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p6_unevaluated_binding_needs_no_capture_HasTwoMembers>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p6_unevaluated_binding_needs_no_capture_HasTwoMembers);
        LifetimeTracked::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        LifetimeTracked::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        LifetimeTracked::constructor_1(&raw mut (*this).a);
        LifetimeTracked::constructor_1(&raw mut (*this).b);
    }
}
pub unsafe fn test_20() -> Result<(), Exc> {
    LifetimeTracked::reset()?;
    object!(
        p,
        (p6_unevaluated_binding_needs_no_capture_HasTwoMembers),
        |p| {
            LifetimeTracked::constructor_1(&raw mut (*p).a);
            LifetimeTracked::constructor_1(&raw mut (*p).b);
        }
    );
    let __decomp_21: *mut p6_unevaluated_binding_needs_no_capture_HasTwoMembers = &mut p;
    let mut f: FnPtr<fn() -> Result<usize, Exc>> =
        FnPtr::<fn() -> Result<usize, Exc>>::new(|| -> Result<usize, Exc> {
            unsafe {
                return Ok(::std::mem::size_of::<LifetimeTracked>());
            }
        });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((f.call()?) == (::std::mem::size_of::<LifetimeTracked>())));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
    Ok(())
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p7_member_access_captures_this_HasMemberUsedInLambda {
    pub x: LifetimeTracked,
    pub n: i32,
}
impl p7_member_access_captures_this_HasMemberUsedInLambda {
    pub unsafe fn makeLambda(
        this: LvalueRef<Self>,
    ) -> Result<FnPtr<fn() -> Result<i32, Exc>>, Exc> {
        let this = (this.as_ptr() as *mut p7_member_access_captures_this_HasMemberUsedInLambda);
        return Ok(lambda!(
            {
                let this_: *mut p7_member_access_captures_this_HasMemberUsedInLambda = this;
            },
            || -> Result<i32, Exc> {
                LifetimeTracked::use_(LvalueRef::bind(&raw const (*this_).x))?;
                return Ok((*this_).n);
            }
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p7_member_access_captures_this_HasMemberUsedInLambda>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p7_member_access_captures_this_HasMemberUsedInLambda);
        LifetimeTracked::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p7_member_access_captures_this_HasMemberUsedInLambda>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p7_member_access_captures_this_HasMemberUsedInLambda);
        LifetimeTracked::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        LifetimeTracked::constructor_1(&raw mut (*this).x);
        (&raw mut (*this).n).write(1);
    }
}
pub unsafe fn test_22() -> Result<(), Exc> {
    LifetimeTracked::reset()?;
    object!(
        c,
        p7_member_access_captures_this_HasMemberUsedInLambda::constructor_1()
    );
    let mut f: FnPtr<fn() -> Result<i32, Exc>> =
        p7_member_access_captures_this_HasMemberUsedInLambda::makeLambda(LvalueRef::bind(
            &raw mut c,
        ))?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((f.call()?) == (1)));
    assert!(((c.x.uses) == (1)));
    c.n = 10;
    assert!(((f.call()?) == (10)));
    assert!(((c.x.uses) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    Ok(())
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    pub x: LifetimeTracked,
}
impl p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    pub unsafe fn sizer(this: LvalueRef<Self>) -> Result<FnPtr<fn() -> Result<usize, Exc>>, Exc> {
        let this =
            (this.as_ptr() as *mut p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda);
        return Ok(FnPtr::<fn() -> Result<usize, Exc>>::new(
            || -> Result<usize, Exc> {
                unsafe {
                    return Ok(::std::mem::size_of::<LifetimeTracked>());
                }
            },
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda);
        LifetimeTracked::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda);
        LifetimeTracked::constructor_2(&raw mut (*this).x, LvalueRef::bind(&(*_a0).x));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        LifetimeTracked::constructor_1(&raw mut (*this).x);
    }
}
pub unsafe fn test_23() -> Result<(), Exc> {
    LifetimeTracked::reset()?;
    object!(
        c,
        p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda::constructor_1()
    );
    let mut f: FnPtr<fn() -> Result<usize, Exc>> =
        p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda::sizer(LvalueRef::bind(
            &raw mut c,
        ))?;
    assert!(((f.call()?) == (::std::mem::size_of::<LifetimeTracked>())));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
    Ok(())
}
pub static mut noisy_calls_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn noisy_25() -> Result<i32, Exc> {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut noisy_calls_24)).prefix_inc();
    return Ok(1);
}
pub unsafe fn test_26() -> Result<(), Exc> {
    LifetimeTracked::reset()?;
    assert!(
        ((::std::mem::size_of::<LifetimeTracked>()) == (::std::mem::size_of::<LifetimeTracked>()))
    );
    assert!(((::std::mem::size_of::<i32>()) == (::std::mem::size_of::<i32>())));
    assert!((!(false)));
    assert!((!(false)));
    let mut n: i32 = 3;
    assert!(((n) == (3)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut noisy_calls_24)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((noisy_25()?) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut noisy_calls_24)) == (1)));
    Ok(())
}
pub static mut t_ctors_27: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    __empty: u8,
}
impl p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut t_ctors_27)).prefix_inc();
    }
}
pub unsafe fn test_28() -> Result<(), Exc> {
    let mut p: *mut p9_destructor_not_potentially_invoked_HasUndefinedDestructor = {
        let __p: *mut p9_destructor_not_potentially_invoked_HasUndefinedDestructor = Box::leak(
            Box::new(<p9_destructor_not_potentially_invoked_HasUndefinedDestructor>::zero_init()),
        );
        p9_destructor_not_potentially_invoked_HasUndefinedDestructor::constructor_1(__p);
        __p
    };
    assert!((!((p).is_null())));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut t_ctors_27)) == (1)));
    Ok(())
}
pub static mut ctor_calls_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p9_unused_copy_constructor_HasUndefinedCopyCtor {
    pub value: i32,
}
impl p9_unused_copy_constructor_HasUndefinedCopyCtor {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(3);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctor_calls_29)).prefix_inc();
    }
}
pub unsafe fn read_30(
    object: LvalueRef<Const<p9_unused_copy_constructor_HasUndefinedCopyCtor>>,
) -> Result<i32, Exc> {
    let object = (object.as_ptr() as *const p9_unused_copy_constructor_HasUndefinedCopyCtor);
    return Ok((*object).value);
}
pub unsafe fn test_31() -> Result<(), Exc> {
    object!(
        a,
        p9_unused_copy_constructor_HasUndefinedCopyCtor::constructor_1()
    );
    assert!(((read_30(LvalueRef::bind(&a),)?) == (3)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctor_calls_29)) == (1)));
    Ok(())
}
pub static mut m_ctors_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    __empty: u8,
}
impl p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut m_ctors_32)).prefix_inc();
    }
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
pub struct p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment {
    pub m: p9_unused_implicit_assignment_HasUndefinedCopyAssignment,
}
impl p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment {
    pub unsafe fn constructor_1(this: *mut Self) {
        p9_unused_implicit_assignment_HasUndefinedCopyAssignment::constructor_1(&raw mut (*this).m);
    }
}
pub unsafe fn test_33() -> Result<(), Exc> {
    object!(
        a,
        p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment::constructor_1()
    );
    object!(
        b,
        p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment::constructor_1()
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut m_ctors_32)) == (2)));
    Ok(())
}
pub static mut else_runs_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn g_35() -> Result<(), Exc> {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_34)).prefix_inc();
    }
    Ok(())
}
pub unsafe fn test_36() -> Result<(), Exc> {
    LifetimeTracked::reset()?;
    g_35()?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_34)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
    Ok(())
}
pub static mut else_runs_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn g_38(mut _a0: i32) -> Result<(), Exc> {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37)).prefix_inc();
    }
    Ok(())
}
pub unsafe fn g_39(mut _a0: libc::c_char) -> Result<(), Exc> {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37)).prefix_inc();
    }
    Ok(())
}
pub unsafe fn test_40() -> Result<(), Exc> {
    LifetimeTracked::reset()?;
    g_38(1)?;
    g_39(('c' as libc::c_char))?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
    Ok(())
}
pub static mut else_runs_41: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn g_43() -> Result<(), Exc> {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_41)).prefix_inc();
    }
    Ok(())
}
pub unsafe fn test_44() -> Result<(), Exc> {
    LifetimeTracked::reset()?;
    g_43()?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_41)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
    Ok(())
}
pub static mut g_calls_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn g_46() -> Result<(), Exc> {
    {}
    (*std::cell::LazyCell::force_mut(&mut *&raw mut g_calls_45)).prefix_inc();
    Ok(())
}
pub unsafe fn test_47() -> Result<(), Exc> {
    g_46()?;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_calls_45)) == (1)));
    Ok(())
}
pub static mut x1_48: std::cell::LazyCell<*mut p13_pointer_to_incomplete_class_X> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut x2_49: std::cell::LazyCell<*mut p13_pointer_to_incomplete_class_X> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn identity_50(
    mut p: *mut p13_pointer_to_incomplete_class_X,
) -> Result<*mut p13_pointer_to_incomplete_class_X, Exc> {
    return Ok(p);
}
pub unsafe fn test_51() -> Result<(), Exc> {
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut x1_48)).is_null()));
    assert!(
        ((identity_50((*std::cell::LazyCell::force_mut(&mut *&raw mut x2_49)),)?)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut x1_48)))
    );
    let mut pp: *mut *mut p13_pointer_to_incomplete_class_X =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut x1_48))
            as *mut *mut p13_pointer_to_incomplete_class_X);
    assert!(((*pp).is_null()));
    Ok(())
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0().unwrap() as i32);
    }
}
unsafe fn main_0() -> Result<i32, Exc> {
    test_5()?;
    test_6()?;
    test_7()?;
    test_9()?;
    test_11()?;
    test_13()?;
    test_14()?;
    test_15()?;
    test_16()?;
    test_17()?;
    test_19()?;
    test_20()?;
    test_22()?;
    test_23()?;
    test_26()?;
    test_28()?;
    test_31()?;
    test_33()?;
    test_36()?;
    test_40()?;
    test_44()?;
    test_47()?;
    test_51()?;
    return Ok(0);
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct p13_pointer_to_incomplete_class_X;
impl Destructible for p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "p9_destructor_not_potentially_invoked_HasUndefinedDestructor::destroy is never defined"
        )
    }
}
impl CopyAssignable for p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "p9_unused_implicit_assignment_HasUndefinedCopyAssignment::copy_assign is never defined"
        )
    }
}
unsafe impl p4_1_pure_virtual_without_definition_HasPureVirtual
    for p4_1_pure_virtual_without_definition_OverridesPureVirtual
{
    unsafe fn f(&mut self) -> Result<(), Exc> {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_10)).prefix_inc();
        Ok(())
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copyCount_0);
    std::cell::LazyCell::force(&*&raw const ctorCount_1);
    std::cell::LazyCell::force(&*&raw const copyCount_2);
    std::cell::LazyCell::force(&*&raw const dtorCount_3);
    std::cell::LazyCell::force(&*&raw const useCount_4);
    std::cell::LazyCell::force(&*&raw const left_8);
    std::cell::LazyCell::force(&*&raw const derived_calls_10);
    std::cell::LazyCell::force(&*&raw const global_12);
    std::cell::LazyCell::force(&*&raw const copies_18);
    std::cell::LazyCell::force(&*&raw const noisy_calls_24);
    std::cell::LazyCell::force(&*&raw const t_ctors_27);
    std::cell::LazyCell::force(&*&raw const ctor_calls_29);
    std::cell::LazyCell::force(&*&raw const m_ctors_32);
    std::cell::LazyCell::force(&*&raw const else_runs_34);
    std::cell::LazyCell::force(&*&raw const else_runs_37);
    std::cell::LazyCell::force(&*&raw const else_runs_41);
    std::cell::LazyCell::force(&*&raw const g_calls_45);
    std::cell::LazyCell::force(&*&raw const x1_48);
    std::cell::LazyCell::force(&*&raw const x2_49);
}
