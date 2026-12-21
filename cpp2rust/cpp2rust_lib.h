#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <optional>
#include <string>
#include <vector>

#include "converter/factory.h"

namespace cpp2rust {

std::string TranspileSrc(std::string_view cc_code, Model model,
                         const std::vector<std::string_view> &cxx_flags,
                         const std::string &rules_dir,
                         std::string_view filename);
std::string TranspileDir(std::string_view build_dir, Model model,
                         const std::string &rules_dir);

// Prints the types that each function may throw, unless a file doesn't compile.
// See analysis/may_throw.h.
std::optional<std::string>
DumpMayThrow(std::string_view cc_code,
             const std::vector<std::string_view> &cxx_flags,
             std::string_view filename);
std::optional<std::string> DumpMayThrowDir(std::string_view build_dir);

} // namespace cpp2rust
