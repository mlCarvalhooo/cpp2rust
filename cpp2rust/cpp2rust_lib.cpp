// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "cpp2rust_lib.h"

#include <clang/Tooling/ArgumentsAdjusters.h>
#include <clang/Tooling/CompilationDatabase.h>
#include <clang/Tooling/Tooling.h>

#include <filesystem>

#include "analysis/may_throw_action.h"
#include "compat/platform_flags.h"
#include "converter/converter.h"
#include "converter/models/converter_refcount.h"
#include "frontend_action.h"

namespace cpp2rust {
namespace {
std::vector<std::string>
GetToolArgs(const std::vector<std::string_view> &cxx_flags) {
  auto tool_args = getPlatformClangBeginFlags();
  tool_args.push_back("-fparse-all-comments");
  tool_args.insert(tool_args.end(), cxx_flags.begin(), cxx_flags.end());
  auto end_flags = getPlatformClangEndFlags();
  tool_args.insert(tool_args.end(), end_flags.begin(), end_flags.end());
  return tool_args;
}

// Runs an action over each file in compile_commands.json, in order. Returns
// whether it succeeded.
bool RunOnDir(std::string_view build_dir,
              clang::tooling::FrontendActionFactory &factory) {
  std::string error_message;
  auto compile_dbase = clang::tooling::CompilationDatabase::loadFromDirectory(
      build_dir, error_message);
  if (!compile_dbase) {
    return false;
  }

  std::vector<std::string> files;
  for (const auto &compile_command : compile_dbase->getAllCompileCommands()) {
    files.emplace_back(compile_command.Filename);
  }

  clang::tooling::ClangTool Tool(*compile_dbase, files);
  Tool.appendArgumentsAdjuster(clang::tooling::getInsertArgumentAdjuster(
      getPlatformClangBeginFlags(),
      clang::tooling::ArgumentInsertPosition::BEGIN));
  Tool.appendArgumentsAdjuster(clang::tooling::getInsertArgumentAdjuster(
      getPlatformClangEndFlags(), clang::tooling::ArgumentInsertPosition::END));
  // Redefine __FILE__ to use just the basename, so the generated code
  // doesn't contain system-specific absolute paths.
  Tool.appendArgumentsAdjuster(
      [](const clang::tooling::CommandLineArguments &args,
         llvm::StringRef filename) {
        auto result = args;
        auto basename =
            std::filesystem::path(filename.str()).filename().string();
        result.push_back("-Wno-builtin-macro-redefined");
        result.push_back("-D__FILE__=\"" + basename + "\"");
        return result;
      });
  return Tool.run(&factory) == 0;
}
} // namespace

std::optional<std::string>
DumpMayThrow(std::string_view cc_code,
             const std::vector<std::string_view> &cxx_flags,
             std::string_view filename) {
  MayThrow analysis;
  if (!clang::tooling::runToolOnCodeWithArgs(
          std::make_unique<MayThrowAction>(analysis), cc_code,
          GetToolArgs(cxx_flags),
          std::filesystem::path(filename).filename().string(),
          filename.ends_with(".c") ? CLANG_C_COMPILER : CLANG_CXX_COMPILER)) {
    return std::nullopt;
  }
  analysis.Solve();
  return analysis.Dump();
}

std::optional<std::string> DumpMayThrowDir(std::string_view build_dir) {
  MayThrow analysis;
  MayThrowActionFactory factory(analysis);
  if (!RunOnDir(build_dir, factory)) {
    return std::nullopt;
  }
  analysis.Solve();
  return analysis.Dump();
}

std::string TranspileSrc(std::string_view cc_code, Model model,
                         const std::vector<std::string_view> &cxx_flags,
                         const std::string &rules_dir,
                         std::string_view filename) {
  std::string rs_code;
  clang::tooling::runToolOnCodeWithArgs(
      std::make_unique<FrontendAction>(rs_code, model, /*first=*/true,
                                       rules_dir),
      cc_code, GetToolArgs(cxx_flags),
      std::filesystem::path(filename).filename().string(),
      filename.ends_with(".c") ? CLANG_C_COMPILER : CLANG_CXX_COMPILER);
  Converter::EmitOpaqueRecords(model, rs_code);
  Converter::EmitUndefinedRecordTraits(model, rs_code);
  Converter::EmitDeferredImpls(rs_code);
  Converter::EmitGlobalInits(model, rs_code);
  return rs_code;
}

std::string TranspileDir(std::string_view build_dir, Model model,
                         const std::string &rules_dir) {
  std::string rs_code;
  FrontendActionFactory factory(rs_code, model, rules_dir);
  if (!RunOnDir(build_dir, factory)) {
    return {};
  }
  Converter::EmitOpaqueRecords(model, rs_code);
  Converter::EmitUndefinedRecordTraits(model, rs_code);
  Converter::EmitDeferredImpls(rs_code);
  Converter::EmitGlobalInits(model, rs_code);
  return rs_code;
}
} // namespace cpp2rust
