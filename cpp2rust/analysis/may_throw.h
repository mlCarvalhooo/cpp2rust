#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <map>
#include <set>
#include <string>
#include <vector>

// Computes the types of the exceptions that each function may let escape.
//
// It has two steps:
//  1. Collect() records what each function does that matters for exceptions:
//     what it throws, what it calls, and the try blocks around them.
//  2. Solve() computes the escaping types from those records, repeating until
//     nothing changes, as functions may be recursive.
//
// The records don't refer to the AST, so they may outlive it. A function may be
// defined in any translation unit, so all are collected before solving.
//
// FIXME: The result is an over-approximation: a type that escapes at run time
// is always in the set, except for:
//  - what libraries throw for lack of resources or broken preconditions
//    (std::bad_alloc, std::length_error, std::logic_error), or from code that
//    isn't in the headers, e.g., std::ios_base::failure;
//  - exceptions that go through code that isn't in the headers, unless it's
//    called with a pointer to the function that throws;
//  - functions called through a pointer that was converted from void *;
//  - constructors of thread_local variables at namespace scope;
//  - destructors of exception objects.
namespace clang {
class Sema;
}

namespace cpp2rust {

// A type that can be thrown or caught. Keys identify types, names are for
// people.
struct ExceptionType {
  std::string key;
  std::string name;
  // Classes: the public and unambiguous bases, direct or not.
  std::set<std::string> bases;
  // Pointers: the cv-qualifiers of each level, starting with those of what the
  // pointer points to, and the type at the end of the chain. T ** has 2 levels.
  std::vector<unsigned> pointee_quals;
  std::string pointee;
  std::set<std::string> pointee_bases;
  bool points_to_function = false;
  bool points_to_void = false;
  bool is_member_pointer = false;
  bool is_nullptr = false;
};

struct Handler;

// Something in the body of a function that may raise an exception.
struct Effect {
  enum class Kind {
    Throw,   // target: key of the type
    Rethrow, // throw; inside a handler
    Call,    // target: key of the function or group of functions
    Unknown, // may throw anything
    Try,     // body and handlers
  };
  Kind kind;
  std::string target;
  std::vector<Effect> body;
  std::vector<Handler> handlers;
};

struct Handler {
  bool catches_all = false;
  // Whether it may catch the exceptions of libraries that the analysis ignores.
  bool catches_ignored = false;
  ExceptionType type;
  // Pointers are only converted when caught by value or const reference.
  bool converts_pointers = false;
  std::vector<Effect> body;
};

struct FunctionSummary {
  std::string name;
  std::string location; // sorts functions by file, in source order
  bool is_user = false; // defined by the program, not by a library
  bool has_body = false;
  bool is_weak = false;
  bool is_implicit = false;
  bool is_noexcept = false;
  std::vector<Effect> effects;
  std::set<std::string> overrides; // methods that it overrides directly
};

class MayThrow {
public:
  // Records the functions of a translation unit. Call it once for each unit of
  // the program, always in the same order.
  void Collect(clang::Sema &sema);

  void Solve();

  // One line per function of the program, in source order. Skips implicit
  // functions that don't throw.
  std::string Dump() const;

private:
  friend class Collector;

  using TypeSet = std::set<std::string>;

  // Stands for an exception of any type.
  static constexpr char kUnknown[] = "?";

  TypeSet Evaluate(const std::vector<Effect> &effects,
                   const TypeSet *caught) const;
  TypeSet EvaluateTry(const Effect &effect, const TypeSet *caught) const;
  TypeSet EvaluateFunction(const FunctionSummary &function) const;
  void GroupOverriders();
  void ComputeSignatures();

  std::string Print(const TypeSet &types) const;

  unsigned units_ = 0;
  std::map<std::string, ExceptionType> types_;
  std::map<std::string, FunctionSummary> functions_;
  // The functions that a virtual call, or a call through a type of pointer, may
  // reach. A group may contain other groups.
  std::map<std::string, std::set<std::string>> groups_;
  // The types that each function and group lets escape.
  std::map<std::string, TypeSet> escapes_;
  // The types that the signature of each function must allow. Functions that
  // are called through the same virtual method or type of pointer must have the
  // same signature, so it's the union of what they let escape.
  std::map<std::string, TypeSet> signatures_;
};

// Whether a handler catches an exception of the given type ([except.handle]/3).
bool Catches(const Handler &handler, const ExceptionType &thrown);

} // namespace cpp2rust
