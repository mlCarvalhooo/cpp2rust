// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// C++ exceptions are translated to Rust Results. Every translated function
// returns Result<T, Exc>, and every call propagates the exception:
//
//   int half(int x) {      fn half(x: i32) -> Result<i32, Exc> {
//     if (x % 2)             if x % 2 != 0 {
//       throw 42;              return Err(Exc::Int(Rc::new(RefCell::new(42))));
//                            }
//     return x / 2;          return Ok(x / 2);
//   }                      }
//
//   int quarter(int x) {   fn quarter(x: i32) -> Result<i32, Exc> {
//     return half(half(x));  return Ok(half(half(x)?)?);
//   }                      }
//
//   try {                          match 'try_0: {
//     quarter(6);                    propagate!(break 'try_0, quarter(6));
//                                    Ok::<(), Exc>(())
//   }                              } {
//                                    Ok(()) => {}
//   catch (int e) { f(e); }          Err(Exc::Int(__object)) => { .. }
//                                    Err(__exc) => return Err(__exc),
//                                  }
//
// This file decides which functions return Results and what an exception does
// at each point of the code, and converts throw and try.
//
// It also handles two things that library functions need, as most of them don't
// return Result<T, Exc>: a pointer to one (e.g., p = malloc), and ignoring a
// Result of the Rust library (e.g., that of printf).

#include <llvm/Support/ErrorHandling.h>

#include <algorithm>
#include <cctype>

#include "compiler.h"
#include "converter/converter.h"
#include "converter/converter_lib.h"
#include "converter/rules/registry.h"

namespace cpp2rust {
bool Converter::ReturnsResult(const clang::FunctionDecl *decl) {
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(decl);
      method && method->isLambdaStaticInvoker()) {
    decl = method->getParent()->getLambdaCallOperator();
  }
  // A method of a trait of libcc2rs has the signature that the trait declares.
  // In rules/requirements, noexcept(false) marks those that return a Result.
  if (RuleRegistry::GetEnclosingRequirement(decl)) {
    return decl->getExceptionSpecType() == clang::EST_NoexceptFalse;
  }
  // So do constructors, destructors and, e.g., the copy assignment operator.
  return IsUserDefinedDecl(decl) &&
         !clang::isa<clang::CXXConstructorDecl, clang::CXXDestructorDecl>(
             decl) &&
         !GetMethodTrait(decl);
}

bool Converter::CallReturnsResult(const clang::CallExpr *expr) {
  // There is no callee in a call through a pointer, e.g., p(1).
  auto *callee = expr->getDirectCallee();
  return !callee || ReturnsResult(callee);
}

bool Converter::MayThrow(const clang::Expr *expr) {
  return AnyStmt(expr, [&](const clang::Stmt *stmt) {
    auto *call = clang::dyn_cast<clang::CallExpr>(stmt);
    if (!call) {
      return clang::isa<clang::CXXThrowExpr>(stmt);
    }
    auto *rule = RuleRegistry::GetExprRule(ctx_, call);
    return rule ? rule->throws : CallReturnsResult(call);
  });
}

bool Converter::IsNoexcept(const clang::FunctionDecl *decl) {
  auto *proto = decl->getType()->getAs<clang::FunctionProtoType>();
  if (proto) {
    proto = GetSema().ResolveExceptionSpec(decl->getLocation(), proto);
  }
  return proto && proto->canThrow() == clang::CT_Cannot;
}

// For the throw in each of these:
//
//   try { throw 1; } catch (..) {}            kTry
//   int f() { throw 1; }                      kReturn
//   int f() noexcept { throw 1; }             kTerminate
//   S::S() { throw 1; }                       kUnsupported
Converter::ExceptionExit Converter::GetExceptionExit() {
  // The initializer of a static local is run by a closure of its own.
  if (in_const_initializer_ && curr_function_) {
    return ExceptionExit::kUnsupported;
  }
  if (exception_scope_.try_depth > 0) {
    return ExceptionExit::kTry;
  }
  if (!curr_function_ || IsNoexcept(curr_function_)) {
    return ExceptionExit::kTerminate;
  }
  return ReturnsResult(curr_function_) ? ExceptionExit::kReturn
                                       : ExceptionExit::kUnsupported;
}

std::string Converter::GetTryLabel() const {
  return std::format("'try_{}", exception_scope_.try_depth - 1);
}

// For the exception e:
//
//   kTry            break 'try_0 Err(e)
//   kReturn         return Err(e)
//   kTerminate      panic!("uncaught exception: {:?}", e)
//   kUnsupported    panic!("unsupported exception: {:?}", e)
std::string Converter::ThrowException(std::string_view exception) {
  switch (GetExceptionExit()) {
  case ExceptionExit::kTry:
    return std::format("break {} Err({})", GetTryLabel(), exception);
  case ExceptionExit::kReturn:
    return std::format("return Err({})", exception);
  case ExceptionExit::kTerminate:
    return std::format(R"(panic!("uncaught exception: {{:?}}", {}))",
                       exception);
  case ExceptionExit::kUnsupported:
    return std::format(R"(panic!("unsupported exception: {{:?}}", {}))",
                       exception);
  }
  llvm_unreachable("unknown ExceptionExit");
}

std::string Converter::PropagateException(std::string_view call) {
  return PropagateException(call, GetExceptionExit());
}

// For the call f(x):
//
//   kTry            propagate!(break 'try_0, f(x))
//   kReturn         f(x)?
//   kTerminate      f(x).unwrap()
//   kUnsupported    f(x).expect("unsupported exception")
std::string Converter::PropagateException(std::string_view call,
                                          ExceptionExit exit) {
  switch (exit) {
  case ExceptionExit::kTry:
    return std::format("propagate!(break {}, {})", GetTryLabel(), call);
  case ExceptionExit::kReturn:
    return std::format("{}?", call);
  case ExceptionExit::kTerminate:
    return std::format("{}.unwrap()", call);
  case ExceptionExit::kUnsupported:
    return std::format(R"({}.expect("unsupported exception"))", call);
  }
  llvm_unreachable("unknown ExceptionExit");
}

// The type that throw and catch match on, e.g., long for const long & and for a
// typedef of long.
static clang::QualType GetExceptionType(clang::QualType type) {
  return type.getNonReferenceType().getCanonicalType().getUnqualifiedType();
}

// The variant of the enum Exc for a type from GetExceptionType, e.g., Int.
static std::string_view GetExceptionVariant(clang::QualType type) {
  if (auto *builtin = clang::dyn_cast<clang::BuiltinType>(type)) {
    switch (builtin->getKind()) {
    case clang::BuiltinType::Bool:
      return "Bool";
    case clang::BuiltinType::Char_S:
    case clang::BuiltinType::Char_U:
      return "Char";
    case clang::BuiltinType::SChar:
      return "SignedChar";
    case clang::BuiltinType::UChar:
      return "UnsignedChar";
    case clang::BuiltinType::WChar_S:
    case clang::BuiltinType::WChar_U:
      return "WChar";
    case clang::BuiltinType::Char16:
      return "Char16";
    case clang::BuiltinType::Char32:
      return "Char32";
    case clang::BuiltinType::Short:
      return "Short";
    case clang::BuiltinType::UShort:
      return "UnsignedShort";
    case clang::BuiltinType::Int:
      return "Int";
    case clang::BuiltinType::UInt:
      return "UnsignedInt";
    case clang::BuiltinType::Long:
      return "Long";
    case clang::BuiltinType::ULong:
      return "UnsignedLong";
    case clang::BuiltinType::LongLong:
      return "LongLong";
    case clang::BuiltinType::ULongLong:
      return "UnsignedLongLong";
    case clang::BuiltinType::Int128:
      return "Int128";
    case clang::BuiltinType::UInt128:
      return "UnsignedInt128";
    case clang::BuiltinType::Float:
      return "Float";
    case clang::BuiltinType::Double:
      return "Double";
    case clang::BuiltinType::LongDouble:
      return "LongDouble";
    default:
      break;
    }
  }
  llvm::report_fatal_error(
      "exceptions that are not of an arithmetic type are not supported");
}

// throw 42;    =>    return Err(Exc::Int(Rc::new(RefCell::new(42))))
// throw;       =>    return Err(Exc::Int(__object.clone())), in a catch (int)
//
// The return depends on where the throw is, see ThrowException.
bool Converter::VisitCXXThrowExpr(clang::CXXThrowExpr *expr) {
  auto *object = expr->getSubExpr();
  if (!object) {
    // The exception is a variable of the handler, which isn't visible in
    // others.
    if (exception_scope_.caught.empty()) {
      llvm::report_fatal_error(
          "a rethrow outside of the code of a handler is not supported");
    }
    EmitFresh(ThrowException(exception_scope_.caught));
    return false;
  }
  auto type = GetExceptionType(object->getType());
  auto variant = GetExceptionVariant(type);
  auto value =
      ConvertScalarCast(ConvertFreshRValue(object), object->getType(), type);
  EmitFresh(ThrowException(
      std::format("Exc::{}(Rc::new(RefCell::new({})))", variant, value)));
  return false;
}

// The try block is a labeled block, and not a closure, so that a return, break
// or continue in it still leaves the function or loop around it.
bool Converter::VisitCXXTryStmt(clang::CXXTryStmt *stmt) {
  StrCat("match");
  {
    ScopedValue scope(exception_scope_,
                      {.try_depth = exception_scope_.try_depth + 1,
                       .caught = exception_scope_.caught});
    StrCat(GetTryLabel(), token::kColon);
    PushBrace block(*this);
    ConvertBodyStmts(stmt->getTryBlock());
    StrCat("Ok::<(), Exc>(())");
  }
  PushBrace arms(*this);
  StrCat("Ok(()) => {}");
  bool catches_all = false;
  for (unsigned i = 0; i < stmt->getNumHandlers(); ++i) {
    auto *handler = stmt->getHandler(i);
    ConvertHandler(handler);
    catches_all |= !handler->getExceptionDecl();
  }
  if (!catches_all) {
    // None of the handlers catches it.
    StrCat("Err(__exc) =>", ThrowException("__exc"));
  }
  return false;
}

// catch (int e) { .. }    =>    Err(Exc::Int(__object)) => {
//                                   let mut e: i32 = (*__object.borrow());
//                                   ..
//                               }
// catch (...) { .. }      =>    Err(__exc) => { .. }
void Converter::ConvertHandler(clang::CXXCatchStmt *handler) {
  ScopedValue scope(exception_scope_, {.try_depth = exception_scope_.try_depth,
                                       .caught = "__exc.clone()"});
  auto *var = handler->getExceptionDecl();
  if (!var) {
    StrCat("Err(__exc) =>");
    ConvertBody(handler->getHandlerBlock());
    return;
  }
  auto type = GetExceptionType(var->getType());
  auto variant = GetExceptionVariant(type);
  exception_scope_.caught = std::format("Exc::{}(__object.clone())", variant);
  // For example, size_t & is a pointer to usize, but the object of an exception
  // of its type, unsigned long, is a u64.
  if (var->getType()->isReferenceType() &&
      GetUnsafeTypeAsString(var->getType().getNonReferenceType()) !=
          GetUnsafeTypeAsString(type)) {
    llvm::report_fatal_error(
        "catching this type by reference is not supported");
  }
  StrCat(std::format("Err(Exc::{}(__object)) =>", variant));
  PushBrace body(*this);
  if (var->getDeclName()) {
    ConvertVarDeclSkipInit(var);
    StrCat(token::kAssign, GetCaughtObject(var, type), token::kSemiColon);
  }
  ConvertBodyStmts(handler->getHandlerBlock());
}

std::string Converter::GetCaughtObject(const clang::VarDecl *var,
                                       clang::QualType type) {
  if (var->getType()->isReferenceType()) {
    return "__object.as_ptr()";
  }
  return ConvertScalarCast("(*__object.borrow())", type, var->getType());
}

// The lint of unused Results also complains about those of the Rust library:
//
//   printf("a");    =>    _ = printf!(b"a");
//   (void)f(x);     =>    _ = &(f(x)?);
//   f(x);           =>    f(x)?;               // needs no discard
bool Converter::DiscardsValue(const clang::Stmt *stmt) {
  auto *expr = clang::dyn_cast<clang::Expr>(stmt);
  if (!expr) {
    return false;
  }
  expr = expr->IgnoreParens()->IgnoreImplicit();
  if (auto *cast = clang::dyn_cast<clang::ExplicitCastExpr>(expr)) {
    return cast->getType()->isVoidType() &&
           !cast->getSubExpr()->getType()->isVoidType();
  }
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  auto *rule = call ? RuleRegistry::GetExprRule(ctx_, call) : nullptr;
  return rule && !rule->is_extern && !rule->return_type.type.empty();
}

// A library function doesn't return a Result, but any pointer may be called
// without knowing what it points to. So it points to a function that does:
//
//   p = malloc;    =>    p = Some(__result_c_malloc as ..);
//
//   unsafe fn __result_c_malloc(a0: usize) -> Result<*mut c_void, Exc> {
//     Ok(c_malloc(a0))
//   }
//
// There is only one per library function, as pointers may be compared. Those
// that throw, e.g., qsort, already return a Result.
std::string Converter::GetFunctionPointee(const clang::FunctionDecl *decl) {
  auto function = GetFunctionRefName(decl);
  if (ReturnsResult(decl) || RuleRegistry::Throws(decl)) {
    return function;
  }
  if (decl->isVariadic()) {
    llvm::report_fatal_error(
        "a pointer to a variadic library function is not supported");
  }
  auto name = "__result_" + function;
  std::ranges::replace_if(name, [](char c) { return !std::isalnum(c); }, '_');
  std::string params;
  std::string args;
  for (unsigned i = 0; i < decl->getNumParams(); ++i) {
    params +=
        std::format("a{}: {},", i, ToString(decl->getParamDecl(i)->getType()));
    args += std::format("a{},", i);
  }
  auto value = decl->getReturnType()->isVoidType()
                   ? "()"
                   : ToString(decl->getReturnType());
  auto &wrapper = DeferredImpl(std::format(
      "{} fn {}({}) -> Result<{}, Exc>", keyword_unsafe_, name, params, value));
  wrapper.body = std::format("Ok({}({}))", function, args);
  return name;
}
} // namespace cpp2rust
