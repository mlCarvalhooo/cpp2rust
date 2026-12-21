#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTConsumer.h>
#include <clang/Frontend/CompilerInstance.h>
#include <clang/Frontend/FrontendAction.h>
#include <clang/Tooling/Tooling.h>
#include <llvm/Support/ErrorHandling.h>

#include <memory>

#include "analysis/may_throw.h"

namespace cpp2rust {
// Parses a translation unit and records its functions in the analysis.
class MayThrowAction : public clang::ASTFrontendAction {
public:
  explicit MayThrowAction(MayThrow &analysis) : analysis_(analysis) {}

  std::unique_ptr<clang::ASTConsumer>
  CreateASTConsumer(clang::CompilerInstance &CI, llvm::StringRef) override {
    return std::make_unique<Consumer>(CI, analysis_);
  }

private:
  class Consumer : public clang::ASTConsumer {
  public:
    Consumer(clang::CompilerInstance &CI, MayThrow &analysis)
        : CI_(CI), analysis_(analysis) {}

    void HandleTranslationUnit(clang::ASTContext &) override {
      if (CI_.getDiagnostics().hasErrorOccurred()) {
        llvm::report_fatal_error("the translation unit does not compile");
      }
      analysis_.Collect(CI_.getSema());
    }

  private:
    clang::CompilerInstance &CI_;
    MayThrow &analysis_;
  };

  MayThrow &analysis_;
};

class MayThrowActionFactory : public clang::tooling::FrontendActionFactory {
public:
  explicit MayThrowActionFactory(MayThrow &analysis) : analysis_(analysis) {}

  std::unique_ptr<clang::FrontendAction> create() override {
    return std::make_unique<MayThrowAction>(analysis_);
  }

private:
  MayThrow &analysis_;
};
} // namespace cpp2rust
