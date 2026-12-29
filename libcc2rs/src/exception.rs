// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// C++ exceptions. Every translated function returns Result<T, Exc>, and an
// exception is thrown by returning Err:
//
//     int half(int x) {              fn half(x: i32) -> Result<i32, Exc> {
//       if (x % 2)                     if x % 2 != 0 {
//         throw 42;                      return Err(Exc::Int(Rc::new(RefCell::new(42))));
//                                      }
//       return x / 2;                  return Ok(x / 2);
//     }                              }

use crate::rc::Value;

// An exception, with the thrown object. There is a variant for each C++ type
// that can be thrown, even if some share a Rust type, as a catch (long) doesn't
// catch a long long.
//
// Clones share the object, so `throw;` keeps the changes made by a handler.
#[derive(Clone, Debug)]
pub enum Exc {
    Bool(Value<bool>),
    Char(Value<i8>),
    SignedChar(Value<i8>),
    UnsignedChar(Value<u8>),
    WChar(Value<i32>),
    Char16(Value<u16>),
    Char32(Value<u32>),
    Short(Value<i16>),
    UnsignedShort(Value<u16>),
    Int(Value<i32>),
    UnsignedInt(Value<u32>),
    Long(Value<i64>),
    UnsignedLong(Value<u64>),
    LongLong(Value<i64>),
    UnsignedLongLong(Value<u64>),
    Int128(Value<i128>),
    UnsignedInt128(Value<u128>),
    Float(Value<f32>),
    Double(Value<f64>),
    LongDouble(Value<f64>),
}

// The value of a call in a try block. If the call throws, jumps to the handlers:
//
//     try { half(3); }    =>    match 'try_0: {
//     catch (int e) {}              propagate!(break 'try_0, half(3));
//                                   Ok(())    // nothing was thrown
//                               } { ... }
//
// which expands to:
//
//     match 'try_0: {
//         match half(3) {
//             Ok(value) => value,
//             Err(exc) => break 'try_0 Err(exc),
//         };
//         Ok(())
//     } { ... }
//
// Outside of a try, `half(3)?` is enough.
#[macro_export]
macro_rules! propagate {
    (break $try_block:lifetime, $call:expr) => {
        match $call {
            Ok(value) => value,
            Err(exc) => break $try_block Err(exc),
        }
    };
}
