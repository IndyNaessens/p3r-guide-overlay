#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
windows_target=x86_64-pc-windows-msvc

llvm_ar=$(clang -print-prog-name=llvm-ar)
PATH="$(dirname "$llvm_ar"):$PATH"

# ImGui needs Clang's intrinsic headers before the Windows SDK headers.
clang_resources=$(clang -print-resource-dir)
export XWIN_CROSS_COMPILER=clang
export CFLAGS="-nobuiltininc -I$clang_resources/include"
export CXXFLAGS="$CFLAGS -D_CRT_USE_BUILTIN_OFFSETOF"

cargo xwin build --locked --release --target "$windows_target" --target-dir target
cp "target/$windows_target/release/p3r_guide_asi.dll" P3RGuide.asi
echo "Built $PWD/P3RGuide.asi"
