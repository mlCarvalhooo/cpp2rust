// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "analysis/may_throw.h"

#include <clang/AST/ASTContext.h>
#include <clang/AST/CXXInheritance.h>
#include <clang/AST/DeclCXX.h>
#include <clang/AST/ExprCXX.h>
#include <clang/AST/Mangle.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/AST/StmtCXX.h>
#include <clang/Basic/SourceManager.h>
#include <clang/Sema/Sema.h>
#include <llvm/ADT/EquivalenceClasses.h>
#include <llvm/ADT/STLExtras.h>
#include <llvm/ADT/StringExtras.h>
#include <llvm/ADT/StringMap.h>
#include <llvm/ADT/StringSet.h>

#include <deque>
#include <format>
#include <memory>
#include <optional>
#include <utility>

#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {

// Implicit members belong to whoever wrote the class.
bool IsUserFunction(const clang::FunctionDecl *function) {
  auto *method = clang::dyn_cast<clang::CXXMethodDecl>(function);
  return method && method->isImplicit() ? IsUserDefinedDecl(method->getParent())
                                        : IsUserDefinedDecl(function);
}

// Unlike Decl::isInStdNamespace(), it's also true for methods.
bool IsInStd(const clang::FunctionDecl *function) {
  return function->getDeclContext()
      ->getEnclosingNamespaceContext()
      ->isStdNamespace();
}

// Gives a unique key to each function and type. Those that other translation
// units may refer to have the same key in all of them: their mangled name.
class Keys {
public:
  Keys(clang::ASTContext &ctx, unsigned unit)
      : ctx_(ctx), unit_(unit), mangler_(ctx.createMangleContext()) {}

  std::string Get(const clang::FunctionDecl *function) {
    if (!IsShared(function)) {
      return GetLocalKey(function);
    }
    return GetMangledName(*mangler_, function);
  }

  std::string Get(clang::QualType type) {
    type = ctx_.getCanonicalType(type).getUnqualifiedType();
    if (auto *tag = type->getAsTagDecl(); tag && !IsShared(tag)) {
      return GetLocalKey(tag);
    }
    if (type->isPointerType()) {
      auto pointee = type->getPointeeType();
      return std::format("*{}{}", pointee.getCVRQualifiers(), Get(pointee));
    }
    std::string key;
    llvm::raw_string_ostream os(key);
    mangler_->mangleCanonicalTypeName(type, os);
    return key;
  }

private:
  clang::ASTContext &ctx_;
  unsigned unit_;
  std::unique_ptr<clang::MangleContext> mangler_;
  std::map<const clang::Decl *, size_t> local_;

  // Whether other translation units may refer to it.
  static bool IsShared(const clang::NamedDecl *decl) {
    auto *method = clang::dyn_cast<clang::CXXMethodDecl>(decl);
    auto *record = method ? method->getParent()
                          : clang::dyn_cast<clang::CXXRecordDecl>(decl);
    return decl->isExternallyVisible() && !decl->getParentFunctionOrMethod() &&
           !(record && record->isLambda());
  }

  std::string GetLocalKey(const clang::Decl *decl) {
    auto [it, _] = local_.try_emplace(decl->getCanonicalDecl(), local_.size());
    return std::format("unit{}#{}", unit_, it->second);
  }
};

std::set<std::string> GetCatchableBases(clang::ASTContext &ctx, Keys &keys,
                                        clang::QualType type) {
  std::set<std::string> bases;
  auto *record = type->getAsCXXRecordDecl();
  if (!record || !record->hasDefinition()) {
    return bases;
  }
  record->forallBases([&](const clang::CXXRecordDecl *base) {
    clang::CXXBasePaths paths;
    auto base_type = ctx.getCanonicalTagType(base);
    if (record->isDerivedFrom(base, paths) && !paths.isAmbiguous(base_type) &&
        paths.front().Access == clang::AS_public) {
      bases.insert(keys.Get(base_type));
    }
    return true;
  });
  return bases;
}

clang::QualType RemoveNoexcept(clang::ASTContext &ctx, clang::QualType type) {
  return type->isFunctionProtoType()
             ? ctx.getFunctionTypeWithExceptionSpec(type, clang::EST_None)
             : type;
}

ExceptionType GetExceptionType(clang::ASTContext &ctx, Keys &keys,
                               clang::QualType type) {
  type = ctx.getCanonicalType(type).getUnqualifiedType();
  ExceptionType result;
  result.key = keys.Get(type);
  result.name = type.getAsString(ctx.getPrintingPolicy());
  result.bases = GetCatchableBases(ctx, keys, type);
  result.is_nullptr = type->isNullPtrType();
  result.is_member_pointer = type->isMemberPointerType();
  while (type->isPointerType()) {
    type = type->getPointeeType();
    result.pointee_quals.push_back(type.getCVRQualifiers());
    type = type.getUnqualifiedType();
  }
  if (!result.pointee_quals.empty()) {
    result.points_to_function = type->isFunctionType();
    result.points_to_void = type->isVoidType();
    result.pointee = keys.Get(type);
    result.pointee_bases = GetCatchableBases(ctx, keys, type);
    if (type->isFunctionType()) {
      // A pointer to a noexcept function converts to one that may throw.
      result.pointee_bases.insert(keys.Get(RemoveNoexcept(ctx, type)));
    }
  }
  return result;
}

// The key of a class of namespace std.
std::string GetStdKey(llvm::StringRef name) {
  return std::format("_ZTSSt{}{}", name.size(), name.str());
}

// An exception of the standard library, whose class the translation unit may
// not define.
std::optional<ExceptionType> GetStdException(llvm::StringRef name) {
  static const llvm::StringMap<std::vector<const char *>> bases = {
      {"bad_any_cast", {"bad_cast", "exception"}},
      {"bad_cast", {"exception"}},
      {"bad_function_call", {"exception"}},
      {"bad_optional_access", {"exception"}},
      {"bad_typeid", {"exception"}},
      {"bad_variant_access", {"exception"}},
      {"bad_weak_ptr", {"exception"}},
      {"domain_error", {"logic_error", "exception"}},
      {"future_error", {"logic_error", "exception"}},
      {"invalid_argument", {"logic_error", "exception"}},
      {"out_of_range", {"logic_error", "exception"}},
      {"overflow_error", {"runtime_error", "exception"}},
      {"range_error", {"runtime_error", "exception"}},
      {"regex_error", {"runtime_error", "exception"}},
      {"runtime_error", {"exception"}},
      {"system_error", {"runtime_error", "exception"}},
      {"underflow_error", {"runtime_error", "exception"}},
  };
  auto it = bases.find(name);
  if (it == bases.end()) {
    return std::nullopt;
  }
  ExceptionType type{.key = GetStdKey(name),
                     .name = std::format("std::{}", name.str())};
  for (const auto *base : it->second) {
    type.bases.insert(GetStdKey(base));
  }
  return type;
}

// The names of the exceptions thrown by a library function whose code isn't
// available. Libraries throw through functions like
// std::__throw_out_of_range(), so there's no need to know the others.
std::vector<llvm::StringRef> GetLibraryThrows(llvm::StringRef name) {
  static const llvm::StringSet<> string_to_number = {
      "stoi", "stol", "stoul", "stoll", "stoull", "stof", "stod", "stold"};
  if (string_to_number.contains(name)) {
    return {"invalid_argument", "out_of_range"};
  }
  // Streams throw it if they have no locale.
  if (name.consume_front("__throw_") && name != "bad_cast") {
    name.consume_back("_fmt");
    return {name};
  }
  return {};
}

// See the exceptions to the result in the header.
bool IsIgnoredInLibrary(const ExceptionType &type) {
  static const std::set<std::string> ignored = {
      GetStdKey("bad_alloc"), GetStdKey("bad_array_new_length"),
      GetStdKey("length_error"), GetStdKey("logic_error")};
  return ignored.contains(type.key);
}
} // namespace

bool Catches(const Handler &handler, const ExceptionType &thrown) {
  const auto &type = handler.type;
  if (handler.catches_all || type.key == thrown.key ||
      thrown.bases.contains(type.key)) {
    return true;
  }
  if (!handler.converts_pointers) {
    return false;
  }
  if (thrown.is_nullptr) {
    return !type.pointee_quals.empty() || type.is_member_pointer;
  }
  const auto &from = thrown.pointee_quals;
  const auto &to = type.pointee_quals;
  if (from.empty() || to.empty()) {
    return false;
  }
  if (type.pointee == thrown.pointee && from.size() == to.size()) {
    // [conv.qual]: qualifiers can be added, and when they are below the first
    // level, all the levels above must be const.
    bool all_const = true;
    for (size_t i = 0; i < from.size(); ++i) {
      if ((from[i] & ~to[i]) || (from[i] != to[i] && !all_const)) {
        return false;
      }
      all_const &= (to[i] & clang::Qualifiers::Const) != 0;
    }
    return true;
  }
  if (to.size() != 1 || (from[0] & ~to[0])) {
    return false;
  }
  return (type.points_to_void && !thrown.points_to_function) ||
         (from.size() == 1 && thrown.pointee_bases.contains(type.pointee));
}

// Fills the records of MayThrow with the functions of a translation unit.
class Collector : public clang::RecursiveASTVisitor<Collector> {
public:
  Collector(MayThrow &result, clang::Sema &sema, unsigned unit)
      : result_(result), sema_(sema), ctx_(sema.getASTContext()),
        keys_(ctx_, unit), unit_(unit) {}

  bool shouldVisitTemplateInstantiations() const { return true; }

  void Run() {
    TraverseDecl(ctx_.getTranslationUnitDecl());
    // Library functions are only looked into when they are reached, as they
    // may call functions of the program.
    while (!pending_.empty()) {
      auto *function = pending_.back();
      pending_.pop_back();
      CollectFunction(function);
    }
  }

  bool VisitFunctionDecl(clang::FunctionDecl *function) {
    if (!function->isDependentContext() && function->hasBody() &&
        IsUserDefinedDecl(function)) {
      Reach(function);
    }
    return true;
  }

  bool VisitLambdaExpr(clang::LambdaExpr *lambda) {
    auto *function = lambda->getCallOperator();
    if (!function->isDependentContext()) {
      Reach(function);
    }
    return true;
  }

  // Implicit destructors aren't visited.
  bool VisitCXXRecordDecl(clang::CXXRecordDecl *record) {
    if (record->isThisDeclarationADefinition() &&
        !record->isDependentContext()) {
      if (auto *dtor = record->getDestructor(); dtor && dtor->isImplicit()) {
        VisitCXXMethodDecl(dtor);
      }
    }
    return true;
  }

  bool VisitCXXMethodDecl(clang::CXXMethodDecl *method) {
    if (method->isVirtual() && !method->isDependentContext()) {
      for (auto *overridden : method->overridden_methods()) {
        overridden_[keys_.Get(method)].insert(keys_.Get(overridden));
        Reach(overridden);
      }
      // It may only be called through the method it overrides.
      Reach(method);
    }
    return true;
  }

  // An exception in the initializer of a global calls std::terminate, but the
  // initializer may take the address of functions.
  bool VisitVarDecl(clang::VarDecl *var) {
    if (var->hasGlobalStorage() && !var->isStaticLocal() && var->hasInit() &&
        !var->getDeclContext()->isDependentContext() &&
        !var->getType()->isDependentType() &&
        !var->getInit()->isValueDependent() && IsUserDefinedDecl(var)) {
      std::vector<Effect> ignored;
      AddEffects(var->getInit(), ignored);
    }
    return true;
  }

private:
  using Effects = std::vector<Effect>;

  MayThrow &result_;
  clang::Sema &sema_;
  clang::ASTContext &ctx_;
  Keys keys_;
  unsigned unit_;
  std::set<std::string> reached_;
  std::map<std::string, std::set<std::string>> overridden_;
  std::vector<const clang::FunctionDecl *> pending_;
  bool in_library_ = false;

  std::string Reach(const clang::FunctionDecl *function) {
    auto key = keys_.Get(function);
    if (reached_.insert(key).second) {
      pending_.push_back(function);
    }
    return key;
  }

  void AddThrow(ExceptionType type, Effects &effects) {
    effects.push_back({.kind = Effect::Kind::Throw, .target = type.key});
    // Its class may be incomplete in other translation units.
    auto &entry = result_.types_[type.key];
    if (entry.key.empty() || entry.bases.size() < type.bases.size()) {
      entry = std::move(type);
    }
  }

  void AddStdThrow(llvm::StringRef name, Effects &effects) {
    if (auto type = GetStdException(name)) {
      AddThrow(std::move(*type), effects);
    }
  }

  bool IsNoexcept(const clang::FunctionDecl *function) {
    auto *type = function->getType()->getAs<clang::FunctionProtoType>();
    if (!type) {
      return false;
    }
    if (clang::isUnresolvedExceptionSpec(type->getExceptionSpecType())) {
      type = sema_.ResolveExceptionSpec(function->getLocation(), type);
    }
    return type && type->isNothrow();
  }

  static std::string GetVirtualGroup(const std::string &method) {
    return "virtual " + method;
  }

  std::string GetPointerGroup(clang::QualType function_type) {
    // In C, a function without a prototype is compatible with any parameters.
    return function_type->isFunctionNoProtoType()
               ? "pointer"
               : "pointer " + keys_.Get(RemoveNoexcept(ctx_, function_type));
  }

  void TakeAddress(const clang::FunctionDecl *function,
                   clang::QualType function_type) {
    auto group = GetPointerGroup(function_type);
    result_.groups_[group].insert(Reach(function));
    if (group != "pointer") {
      result_.groups_["pointer"].insert(group);
    }
  }

  std::string GetFunctionName(const clang::FunctionDecl *function) {
    std::string name;
    llvm::raw_string_ostream os(name);
    auto *method = clang::dyn_cast<clang::CXXMethodDecl>(function);
    if (method && method->getParent()->isLambda()) {
      os << "lambda";
    } else {
      function->getNameForDiagnostic(os, ctx_.getPrintingPolicy(), true);
    }
    os << '(';
    llvm::interleaveComma(function->parameters(), os, [&](auto *param) {
      os << param->getType().getAsString(ctx_.getPrintingPolicy());
    });
    os << ')';
    return name;
  }

  void CollectFunction(const clang::FunctionDecl *function) {
    auto key = keys_.Get(function);
    FunctionSummary summary;
    summary.name = GetFunctionName(function);
    const auto &src_mgr = ctx_.getSourceManager();
    auto loc = src_mgr.getExpansionLoc(function->getLocation());
    summary.location = std::format("{:06}:{:08}:{:06}", unit_,
                                   src_mgr.getExpansionLineNumber(loc),
                                   src_mgr.getExpansionColumnNumber(loc));
    summary.is_user = IsUserFunction(function);
    summary.is_implicit = function->isImplicit();
    summary.is_noexcept = IsNoexcept(function);
    if (auto it = overridden_.find(key); it != overridden_.end()) {
      summary.overrides = it->second;
    }

    in_library_ = !summary.is_user;
    const clang::FunctionDecl *definition = nullptr;
    if (function->hasBody(definition)) {
      summary.has_body = true;
      summary.is_weak = definition->hasAttr<clang::WeakAttr>();
      AddBody(definition, summary.effects);
    } else if (in_library_) {
      AddUnavailableBody(function, summary.effects);
    } else if (!function->isDefaulted() && !function->isPureVirtual() &&
               !function->isDeleted()) {
      summary.effects.push_back({.kind = Effect::Kind::Unknown});
    }
    if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(function)) {
      for (auto *field : dtor->getParent()->fields()) {
        AddDestructor(field->getType(), summary.effects);
      }
      for (const auto &base : dtor->getParent()->bases()) {
        AddDestructor(base.getType(), summary.effects);
      }
    }

    // Other translation units may have recorded it already. At most one has its
    // body, except for inline and weak functions.
    auto &entry = result_.functions_[key];
    summary.overrides.insert(entry.overrides.begin(), entry.overrides.end());
    if (entry.name.empty() || (summary.has_body && !entry.has_body) ||
        (summary.has_body && !summary.is_weak && entry.is_weak)) {
      entry = std::move(summary);
    } else {
      entry.overrides = std::move(summary.overrides);
    }
  }

  void AddUnavailableBody(const clang::FunctionDecl *function,
                          Effects &effects) {
    if (function->getIdentifier() && IsInStd(function)) {
      for (auto name : GetLibraryThrows(function->getName())) {
        AddStdThrow(name, effects);
      }
      if (function->getName() == "rethrow_exception") {
        effects.push_back({.kind = Effect::Kind::Unknown});
      }
    }
    // It may call the functions it's given, like qsort does.
    for (auto *param : function->parameters()) {
      auto type = param->getType();
      if (type->isFunctionPointerType()) {
        auto group = GetPointerGroup(type->getPointeeType());
        effects.push_back({.kind = Effect::Kind::Call, .target = group});
        // Unlike other calls, it's fine if there is no function to call.
        result_.groups_.try_emplace(group);
      }
    }
  }

  void AddBody(const clang::FunctionDecl *function, Effects &effects) {
    Effects inits;
    if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(function)) {
      for (auto *init : ctor->inits()) {
        AddEffects(init->getInit(), inits);
      }
    }
    auto *function_try =
        clang::dyn_cast<clang::CXXTryStmt>(function->getBody());
    if (function_try && (clang::isa<clang::CXXConstructorDecl>(function) ||
                         clang::isa<clang::CXXDestructorDecl>(function))) {
      // The handlers also cover the initializers, and rethrow at the end.
      auto effect = GetTry(function_try);
      llvm::append_range(effect.body, inits);
      for (auto &handler : effect.handlers) {
        handler.body.push_back({.kind = Effect::Kind::Rethrow});
      }
      effects.push_back(std::move(effect));
    } else {
      llvm::append_range(effects, inits);
      AddEffects(function->getBody(), effects);
    }
  }

  void AddCall(const clang::FunctionDecl *callee, bool is_virtual,
               Effects &effects) {
    if (callee->getBuiltinID() && !callee->hasBody()) {
      return;
    }
    auto key = Reach(callee);
    effects.push_back({.kind = Effect::Kind::Call,
                       .target = is_virtual ? GetVirtualGroup(key) : key});
  }

  void AddIndirectCall(clang::QualType function_type, Effects &effects) {
    auto *type = function_type->getAs<clang::FunctionProtoType>();
    if (!type || !type->isNothrow()) {
      effects.push_back({.kind = Effect::Kind::Call,
                         .target = GetPointerGroup(function_type)});
    }
  }

  // Destructors are noexcept unless they say otherwise.
  void AddDestructor(clang::QualType type, Effects &effects,
                     bool is_delete = false) {
    auto *record = ctx_.getBaseElementType(type)->getAsCXXRecordDecl();
    if (!record || type->isReferenceType() || !record->hasDefinition() ||
        record->hasTrivialDestructor()) {
      return;
    }
    if (auto *dtor = record->getDestructor(); dtor && !IsNoexcept(dtor)) {
      AddCall(dtor, is_delete && dtor->isVirtual(), effects);
    }
  }

  Effect GetTry(const clang::CXXTryStmt *stmt) {
    Effect effect{.kind = Effect::Kind::Try};
    AddEffects(stmt->getTryBlock(), effect.body);
    for (unsigned i = 0; i < stmt->getNumHandlers(); ++i) {
      auto *handler_stmt = stmt->getHandler(i);
      Handler handler;
      // The copy of the exception to the handler's variable can't throw: it
      // would call std::terminate.
      if (auto *var = handler_stmt->getExceptionDecl()) {
        auto type = var->getType();
        handler.type =
            GetExceptionType(ctx_, keys_, type.getNonReferenceType());
        handler.converts_pointers =
            !type->isReferenceType() ||
            (type.getNonReferenceType().isConstQualified() &&
             !type.getNonReferenceType().isVolatileQualified());
        auto *record = type.getNonReferenceType()->getAsCXXRecordDecl();
        handler.catches_ignored = record && !IsUserDefinedDecl(record);
        AddDestructor(type, handler.body);
      } else {
        handler.catches_all = true;
        handler.catches_ignored = true;
      }
      AddEffects(handler_stmt->getHandlerBlock(), handler.body);
      effect.handlers.push_back(std::move(handler));
    }
    return effect;
  }

  void AddChildren(const clang::Stmt *stmt, Effects &effects) {
    for (auto *child : stmt->children()) {
      AddEffects(child, effects);
    }
  }

  // The call operator that the pointer made by conversion calls.
  static const clang::FunctionDecl *
  GetConvertedCallOperator(const clang::CXXConversionDecl *conversion) {
    auto *lambda = conversion->getParent();
    auto *args = conversion->getTemplateSpecializationArgs();
    if (!lambda->isGenericLambda() || !args) {
      return lambda->getLambdaCallOperator();
    }
    void *insert_pos = nullptr;
    auto *function =
        lambda->getDependentLambdaCallOperator()->findSpecialization(
            args->asArray(), insert_pos);
    assert(function && "the conversion instantiates the call operator");
    return function;
  }

  // The sizes of the variable-length arrays in type, a GNU extension.
  void AddArraySizes(clang::QualType type, Effects &effects) {
    while (type->isVariablyModifiedType()) {
      if (auto *array = ctx_.getAsVariableArrayType(type)) {
        AddEffects(array->getSizeExpr(), effects);
      }
      auto *array = ctx_.getAsArrayType(type);
      type = array ? array->getElementType() : type->getPointeeType();
      if (type.isNull()) {
        break;
      }
    }
  }

  void AddVar(const clang::VarDecl *var, Effects &effects) {
    AddArraySizes(var->getType(), effects);
    AddEffects(var->getInit(), effects);
    if (auto *decomposition = clang::dyn_cast<clang::DecompositionDecl>(var)) {
      // Variables initialized by calls to get<>().
      for (auto *binding : decomposition->bindings()) {
        if (auto *holding = binding->getHoldingVar()) {
          AddVar(holding, effects);
        }
      }
    }
    if (var->isLocalVarDecl() && !var->isStaticLocal()) {
      AddDestructor(var->getType(), effects);
      if (auto *cleanup = var->getAttr<clang::CleanupAttr>()) {
        AddCall(cleanup->getFunctionDecl(), false, effects);
      }
    }
  }

  void AddCallExpr(const clang::CallExpr *call, Effects &effects) {
    for (auto *arg : call->arguments()) {
      AddEffects(arg, effects);
    }
    auto *callee_expr = call->getCallee();
    auto *callee = call->getDirectCallee();
    if (!callee) {
      AddEffects(callee_expr, effects);
      auto type = callee_expr->getType();
      if (type->isFunctionPointerType()) {
        AddIndirectCall(type->getPointeeType(), effects);
      } else if (type->isFunctionType()) {
        AddIndirectCall(type, effects);
      } else if (!clang::isa<clang::CXXPseudoDestructorExpr>(
                     callee_expr->IgnoreParens())) {
        effects.push_back({.kind = Effect::Kind::Unknown});
      }
      return;
    }

    auto *member =
        clang::dyn_cast<clang::MemberExpr>(callee_expr->IgnoreParenImpCasts());
    if (member) {
      AddEffects(member->getBase(), effects);
    }
    auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee);
    // The conversion of a lambda to a pointer has no body in the AST.
    if (auto *conversion = clang::dyn_cast<clang::CXXConversionDecl>(callee);
        conversion && conversion->getParent()->isLambda()) {
      auto type = conversion->getConversionType();
      if (type->isFunctionPointerType()) {
        TakeAddress(GetConvertedCallOperator(conversion),
                    type->getPointeeType());
      }
      return;
    }
    bool is_virtual =
        method && method->isVirtual() &&
        (!member || member->performsVirtualDispatch(ctx_.getLangOpts()));
    AddCall(callee, is_virtual, effects);
  }

  void AddEffects(const clang::Stmt *stmt, Effects &effects) {
    if (!stmt) {
      return;
    }
    switch (stmt->getStmtClass()) {
    case clang::Stmt::UnaryExprOrTypeTraitExprClass:
      AddArraySizes(clang::cast<clang::UnaryExprOrTypeTraitExpr>(stmt)
                        ->getTypeOfArgument(),
                    effects);
      return;
    case clang::Stmt::CXXTypeidExprClass:
      if (auto *expr = clang::cast<clang::CXXTypeidExpr>(stmt);
          !expr->isTypeOperand() && expr->isPotentiallyEvaluated()) {
        AddEffects(expr->getExprOperand(), effects);
        if (expr->hasNullCheck()) {
          AddStdThrow("bad_typeid", effects);
        }
      }
      return;
    // Not evaluated.
    case clang::Stmt::CXXNoexceptExprClass:
    case clang::Stmt::RequiresExprClass:
      return;
    // Their children don't include the expression that is evaluated.
    case clang::Stmt::CXXDefaultArgExprClass:
      AddEffects(clang::cast<clang::CXXDefaultArgExpr>(stmt)->getExpr(),
                 effects);
      return;
    case clang::Stmt::CXXDefaultInitExprClass:
      AddEffects(clang::cast<clang::CXXDefaultInitExpr>(stmt)->getExpr(),
                 effects);
      return;
    case clang::Stmt::OpaqueValueExprClass:
      AddEffects(clang::cast<clang::OpaqueValueExpr>(stmt)->getSourceExpr(),
                 effects);
      return;
    // The body only runs when the lambda is called.
    case clang::Stmt::LambdaExprClass: {
      auto *lambda = clang::cast<clang::LambdaExpr>(stmt);
      for (auto *init : lambda->capture_inits()) {
        AddEffects(init, effects);
      }
      return;
    }
    case clang::Stmt::CXXTryStmtClass:
      effects.push_back(GetTry(clang::cast<clang::CXXTryStmt>(stmt)));
      return;
    case clang::Stmt::DeclStmtClass:
      for (auto *decl : clang::cast<clang::DeclStmt>(stmt)->decls()) {
        if (auto *var = clang::dyn_cast<clang::VarDecl>(decl)) {
          AddVar(var, effects);
        } else if (auto *name = clang::dyn_cast<clang::TypedefNameDecl>(decl)) {
          AddArraySizes(name->getUnderlyingType(), effects);
        }
      }
      return;
    default:
      break;
    }

    if (auto *call = clang::dyn_cast<clang::CallExpr>(stmt)) {
      AddCallExpr(call, effects);
      return;
    }
    AddChildren(stmt, effects);
    if (auto *throw_expr = clang::dyn_cast<clang::CXXThrowExpr>(stmt)) {
      if (auto *thrown = throw_expr->getSubExpr()) {
        auto type = GetExceptionType(ctx_, keys_, thrown->getType());
        if (!in_library_ || !IsIgnoredInLibrary(type)) {
          AddThrow(std::move(type), effects);
        }
      } else {
        effects.push_back({.kind = Effect::Kind::Rethrow});
      }
    } else if (auto *list = clang::dyn_cast<clang::InitListExpr>(stmt)) {
      // The elements without an initializer.
      AddEffects(list->getArrayFiller(), effects);
    } else if (auto *list =
                   clang::dyn_cast<clang::CXXParenListInitExpr>(stmt)) {
      AddEffects(list->getArrayFiller(), effects);
    } else if (auto *cast = clang::dyn_cast<clang::CXXDynamicCastExpr>(stmt)) {
      if (cast->isGLValue() && cast->getCastKind() == clang::CK_Dynamic) {
        AddStdThrow("bad_cast", effects);
      }
    } else if (auto *cast = clang::dyn_cast<clang::CastExpr>(stmt)) {
      AddPointerCast(cast);
    } else if (auto *construct =
                   clang::dyn_cast<clang::CXXConstructExpr>(stmt)) {
      AddCall(construct->getConstructor(), false, effects);
    } else if (auto *inherited =
                   clang::dyn_cast<clang::CXXInheritedCtorInitExpr>(stmt)) {
      AddCall(inherited->getConstructor(), false, effects);
    } else if (auto *temporary =
                   clang::dyn_cast<clang::CXXBindTemporaryExpr>(stmt)) {
      AddDestructor(temporary->getType(), effects);
    } else if (auto *new_expr = clang::dyn_cast<clang::CXXNewExpr>(stmt)) {
      if (auto *op = new_expr->getOperatorNew(); op && IsUserDefinedDecl(op)) {
        AddCall(op, false, effects);
      }
    } else if (auto *delete_expr =
                   clang::dyn_cast<clang::CXXDeleteExpr>(stmt)) {
      AddDestructor(delete_expr->getDestroyedType(), effects, true);
    } else if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(stmt)) {
      TakeAddressIfFunction(ref->getDecl());
    } else if (auto *member = clang::dyn_cast<clang::MemberExpr>(stmt)) {
      TakeAddressIfFunction(member->getMemberDecl());
    }
  }

  // Functions may be called through a pointer of another type.
  void AddPointerCast(const clang::CastExpr *cast) {
    auto from = cast->getSubExpr()->getType();
    auto to = cast->getType();
    if (cast->getCastKind() == clang::CK_BitCast &&
        from->isFunctionPointerType() && to->isFunctionPointerType()) {
      auto from_group = GetPointerGroup(from->getPointeeType());
      auto to_group = GetPointerGroup(to->getPointeeType());
      if (from_group != to_group) {
        result_.groups_[to_group].insert(from_group);
      }
    }
  }

  // Calls don't get here: AddCallExpr doesn't look at the names it calls.
  void TakeAddressIfFunction(const clang::ValueDecl *decl) {
    auto *function = clang::dyn_cast<clang::FunctionDecl>(decl);
    if (!function || function->isDependentContext()) {
      return;
    }
    auto *method = clang::dyn_cast<clang::CXXMethodDecl>(function);
    if (!method || method->isStatic()) {
      TakeAddress(function, function->getType());
    }
  }
};

void MayThrow::Collect(clang::Sema &sema) {
  Collector(*this, sema, units_++).Run();
}

MayThrow::TypeSet MayThrow::EvaluateTry(const Effect &effect,
                                        const TypeSet *caught) const {
  auto escaping = Evaluate(effect.body, caught);
  TypeSet result;
  for (const auto &handler : effect.handlers) {
    // The first handler that matches wins, so the next ones only see the rest.
    TypeSet handled;
    std::erase_if(escaping, [&](const std::string &type) {
      if (type == kUnknown) {
        handled.insert(type);
        return handler.catches_all;
      }
      bool catches = Catches(handler, types_.at(type));
      if (catches) {
        handled.insert(type);
      }
      return catches;
    });
    if (!handled.empty() || handler.catches_ignored) {
      result.merge(Evaluate(handler.body, &handled));
    }
  }
  result.merge(escaping);
  return result;
}

// caught is the set of types that throw; would rethrow, if in a handler.
MayThrow::TypeSet MayThrow::Evaluate(const std::vector<Effect> &effects,
                                     const TypeSet *caught) const {
  TypeSet result;
  for (const auto &effect : effects) {
    switch (effect.kind) {
    case Effect::Kind::Throw:
      result.insert(effect.target);
      break;
    case Effect::Kind::Rethrow:
      if (caught) {
        result.insert(caught->begin(), caught->end());
        break;
      }
      // It rethrows what a caller is handling.
      [[fallthrough]];
    case Effect::Kind::Unknown:
      result.insert(kUnknown);
      break;
    case Effect::Kind::Call:
      if (auto it = escapes_.find(effect.target); it != escapes_.end()) {
        result.insert(it->second.begin(), it->second.end());
      } else {
        // No function has its address taken with this type of pointer.
        result.insert(kUnknown);
      }
      break;
    case Effect::Kind::Try:
      result.merge(EvaluateTry(effect, caught));
      break;
    }
  }
  return result;
}

MayThrow::TypeSet
MayThrow::EvaluateFunction(const FunctionSummary &function) const {
  return function.is_noexcept ? TypeSet() : Evaluate(function.effects, nullptr);
}

// Fills the groups of virtual methods: each one and its overriders.
void MayThrow::GroupOverriders() {
  for (const auto &[key, function] : functions_) {
    std::vector<std::string> methods = {key};
    std::set<std::string> seen;
    while (!methods.empty()) {
      auto method = std::move(methods.back());
      methods.pop_back();
      if (!seen.insert(method).second) {
        continue;
      }
      groups_["virtual " + method].insert(key);
      if (auto it = functions_.find(method); it != functions_.end()) {
        llvm::append_range(methods, it->second.overrides);
      }
    }
  }
}

void MayThrow::Solve() {
  GroupOverriders();

  // The functions and groups that use each one.
  std::map<std::string, std::set<std::string>> users;
  std::deque<std::string> pending;
  std::set<std::string> is_pending;
  auto evaluate_later = [&](const std::string &function) {
    if (is_pending.insert(function).second) {
      pending.push_back(function);
    }
  };
  escapes_.clear();
  for (const auto &[key, function] : functions_) {
    auto add_users = [&](this auto &self,
                         const std::vector<Effect> &effects) -> void {
      for (const auto &effect : effects) {
        if (effect.kind == Effect::Kind::Call) {
          users[effect.target].insert(key);
        }
        self(effect.body);
        for (const auto &handler : effect.handlers) {
          self(handler.body);
        }
      }
    };
    add_users(function.effects);
    escapes_[key];
    evaluate_later(key);
  }
  for (const auto &[group, members] : groups_) {
    for (const auto &member : members) {
      users[member].insert(group);
    }
    escapes_[group];
  }

  // The sets only grow, and there are finitely many types, so this ends.
  while (!pending.empty()) {
    auto key = std::move(pending.front());
    pending.pop_front();
    is_pending.erase(key);
    auto types = EvaluateFunction(functions_.at(key));
    if (escapes_[key] == types) {
      continue;
    }
    escapes_[key] = types;
    std::vector<std::string> changed = {std::move(key)};
    while (!changed.empty()) {
      auto user_keys = users.find(changed.back());
      changed.pop_back();
      if (user_keys == users.end()) {
        continue;
      }
      for (const auto &user : user_keys->second) {
        if (functions_.contains(user)) {
          evaluate_later(user);
          continue;
        }
        // Groups may have many members, so only add the new types.
        auto &group = escapes_[user];
        auto old_size = group.size();
        group.insert(types.begin(), types.end());
        if (group.size() != old_size) {
          changed.push_back(user);
        }
      }
    }
  }
  ComputeSignatures();
}

void MayThrow::ComputeSignatures() {
  llvm::EquivalenceClasses<llvm::StringRef> same_signature;
  for (const auto &[key, function] : functions_) {
    same_signature.insert(key);
    for (const auto &base : function.overrides) {
      same_signature.unionSets(key, base);
    }
  }
  for (const auto &[group, members] : groups_) {
    // Any function is in the group of functions without a prototype, but only
    // those that are used that way must have the same signature.
    if (!group.starts_with("pointer ")) {
      continue;
    }
    for (const auto &member : members) {
      same_signature.unionSets(group, member);
    }
  }
  std::map<llvm::StringRef, TypeSet> types;
  for (const auto &[key, _] : functions_) {
    const auto &escapes = escapes_.at(key);
    types[same_signature.getLeaderValue(key)].insert(escapes.begin(),
                                                     escapes.end());
  }
  signatures_.clear();
  for (const auto &[key, _] : functions_) {
    signatures_[key] = types[same_signature.getLeaderValue(key)];
  }
}

std::string MayThrow::Print(const TypeSet &types) const {
  std::set<std::string> names;
  for (const auto &type : types) {
    names.insert(type == kUnknown ? "anything" : types_.at(type).name);
  }
  return std::format("{{{}}}", llvm::join(names, ", "));
}

std::string MayThrow::Dump() const {
  std::vector<std::pair<std::string, std::string>> lines; // by location
  for (const auto &[key, function] : functions_) {
    if (!function.is_user ||
        (function.is_implicit && signatures_.at(key).empty())) {
      continue;
    }
    const auto &escapes = escapes_.at(key);
    const auto &signature = signatures_.at(key);
    auto line = std::format("{}: {}", function.name, Print(escapes));
    if (signature != escapes) {
      line += std::format(", signature {}", Print(signature));
    }
    lines.emplace_back(function.location, std::move(line));
  }
  llvm::sort(lines);
  std::string result;
  for (const auto &[_, line] : lines) {
    result += line + '\n';
  }
  return result;
}
} // namespace cpp2rust
