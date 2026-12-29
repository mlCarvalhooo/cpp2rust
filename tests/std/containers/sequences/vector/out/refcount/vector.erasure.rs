#![deny(unused_must_use)]

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() -> Result<(), Exc> {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 1, 3, 1,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!((CxxVector::erase_value((&mut v), (1)) == 3_usize));
    assert!(
        ((((v).size() == 2_usize) && (((v).element((0_usize)).read()) == 2))
            && (((v).element((1_usize)).read()) == 3))
    );
    assert!((CxxVector::erase_value((&mut v), (4)) == 0_usize));
    assert!(((v).size() == 2_usize));
    Ok(())
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_erase_records_Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub payload: i32,
}
impl p1_erase_records_Item {
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p1_erase_records_Item>>,
    ) -> Result<bool, Exc> {
        let this = this.const_cast();
        let other = other.const_cast();
        return Ok(({ this.with(|__s| __s.key) } == { other.with(|__s| __s.key) }));
    }
}
pub fn test_1() -> Result<(), Exc> {
    object!(mut v, (CxxVector<p1_erase_records_Item>), |v| {
        CxxVector::construct(
            (v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p1_erase_records_Item {
                        key: 1,
                        payload: 10,
                    },
                    p1_erase_records_Item {
                        key: 2,
                        payload: 20,
                    },
                    p1_erase_records_Item {
                        key: 1,
                        payload: 30,
                    },
                    p1_erase_records_Item {
                        key: 3,
                        payload: 40,
                    },
                ]))))
                .decay()),
                4,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    assert!(
        (CxxVector::erase_value(
            (&mut v),
            ((Rc::new(RefCell::new(p1_erase_records_Item { key: 1, payload: 0 }))).as_pointer())
                .bind_lvalue_const()
        ) == 2_usize)
    );
    assert!(((v).size() == 2_usize));
    assert!(
        (((v).element((0_usize)).with(|__s| __s.key) == 2)
            && ((v).element((0_usize)).with(|__s| __s.payload) == 20))
    );
    assert!(
        (((v).element((1_usize)).with(|__s| __s.key) == 3)
            && ((v).element((1_usize)).with(|__s| __s.payload) == 40))
    );
    Ok(())
}
pub fn is_odd_2(value: LvalueRef<Const<i32>>) -> Result<bool, Exc> {
    let value = value.const_cast();
    return Ok((((value.read()) % 2) != 0));
}
pub fn is_negative_3(mut value: i32) -> Result<bool, Exc> {
    return Ok((value < 0));
}
pub fn test_4() -> Result<(), Exc> {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (CxxVector::erase_if(
            (&mut v),
            ((Rc::new(RefCell::new(FnPtr::<
                fn(LvalueRef<Const<i32>>) -> Result<bool, Exc>,
            >::new(is_odd_2))))
            .as_pointer())
            .bind_parameter_object()
        )? == 3_usize)
    );
    assert!(
        ((((v).size() == 2_usize) && (((v).element((0_usize)).read()) == 2))
            && (((v).element((1_usize)).read()) == 4))
    );
    assert!(
        (CxxVector::erase_if(
            (&mut v),
            ((Rc::new(RefCell::new(FnPtr::<fn(i32) -> Result<bool, Exc>>::new(
                is_negative_3
            ))))
            .as_pointer())
            .bind_parameter_object()
        )? == 0_usize)
    );
    assert!(((v).size() == 2_usize));
    Ok(())
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p2_erase_if_function_object_Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub payload: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_erase_if_function_object_KeyIs {
    #[offset(0)]
    pub key: i32,
}
impl p2_erase_if_function_object_KeyIs {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        item: LvalueRef<Const<p2_erase_if_function_object_Item>>,
    ) -> Result<bool, Exc> {
        let this = this.const_cast();
        let item = item.const_cast();
        return Ok(({ item.with(|__s| __s.key) } == { this.with(|__s| __s.key) }));
    }
}
pub fn test_5() -> Result<(), Exc> {
    object!(mut v, (CxxVector<p2_erase_if_function_object_Item>), |v| {
        CxxVector::construct(
            (v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p2_erase_if_function_object_Item {
                        key: 1,
                        payload: 10,
                    },
                    p2_erase_if_function_object_Item {
                        key: 2,
                        payload: 20,
                    },
                    p2_erase_if_function_object_Item {
                        key: 1,
                        payload: 30,
                    },
                    p2_erase_if_function_object_Item {
                        key: 3,
                        payload: 40,
                    },
                ]))))
                .decay()),
                4,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    assert!(
        (CxxVector::erase_if(
            (&mut v),
            ((Rc::new(RefCell::new(p2_erase_if_function_object_KeyIs { key: 1 }))).as_pointer())
                .bind_parameter_object()
        )? == 2_usize)
    );
    assert!(((v).size() == 2_usize));
    assert!(
        (((v).element((0_usize)).with(|__s| __s.key) == 2)
            && ((v).element((0_usize)).with(|__s| __s.payload) == 20))
    );
    assert!(
        (((v).element((1_usize)).with(|__s| __s.key) == 3)
            && ((v).element((1_usize)).with(|__s| __s.payload) == 40))
    );
    Ok(())
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_erase_if_int_result_Remainder {
    #[offset(0)]
    pub divisor: i32,
}
impl p2_erase_if_int_result_Remainder {
    pub fn operator_call(this: LvalueRef<Const<Self>>, value: LvalueRef<i32>) -> Result<i32, Exc> {
        let this = this.const_cast();
        let value = value.as_pointer();
        return Ok(({ (value.read()) } % { this.with(|__s| __s.divisor) }));
    }
}
pub fn test_6() -> Result<(), Exc> {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([3, 4, 6, 7, 9,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (CxxVector::erase_if(
            (&mut v),
            ((Rc::new(RefCell::new(p2_erase_if_int_result_Remainder {
                divisor: 3,
            })))
            .as_pointer())
            .bind_parameter_object()
        )? == 2_usize)
    );
    assert!(
        (((((v).size() == 3_usize) && (((v).element((0_usize)).read()) == 3))
            && (((v).element((1_usize)).read()) == 6))
            && (((v).element((2_usize)).read()) == 9))
    );
    Ok(())
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0().unwrap());
}
fn main_0() -> Result<i32, Exc> {
    ({ test_0()? });
    ({ test_1()? });
    ({ test_4()? });
    ({ test_5()? });
    ({ test_6()? });
    return Ok(0);
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p1_erase_records_Item
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({
                Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
                    .expect("unsupported exception")
            }),
        );
    }
}
impl Invocable<(LvalueRef<p2_erase_if_function_object_Item>,)>
    for p2_erase_if_function_object_KeyIs
{
    type InvocableResult = bool;
    fn invoke(
        f: LvalueRef<Self>,
        __args: (LvalueRef<p2_erase_if_function_object_Item>,),
    ) -> Result<bool, Exc> {
        let (args,) = __args;
        let f = f.as_pointer();
        let args = args.as_pointer();
        Ok(({
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )?
        }))
    }
}
impl Invocable<(LvalueRef<i32>,)> for p2_erase_if_int_result_Remainder {
    type InvocableResult = i32;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>,)) -> Result<i32, Exc> {
        let (args,) = __args;
        let f = f.as_pointer();
        let args = args.as_pointer();
        Ok(({
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )?
        }))
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p1_erase_records_Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p2_erase_if_function_object_Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p1_erase_records_Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_erase_if_function_object_Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
