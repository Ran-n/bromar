#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/28 00:32:15.015070
#+ Revised: 	2026/12/28 00:32:15.015070
# ------------------------------------------------------------------------------

# Every check of Bromar, in one place: `bash scripts/ci.sh` from anywhere (Git Bash on Windows), before a push and in
# GitHub's workflow. With names it runs only those: `bash scripts/ci.sh fmt clippy`.
#
#   fmt      formatting
#   audit    known vulnerabilities in Cargo.lock
#   clippy   the lints of this system, with warnings as errors
#   test     every test
#   linux    the lints of the Linux code, from Windows; on Linux itself, clippy is that already
#
# fmt and audit take no lock of cargo's, so they run beside the others, which take turns. All of them run even if one
# fails. What a check needs has to be installed; only on GitHub's runner is one left out for lack of it.
# The installer has its own test: packaging/windows/test-installer.ps1.
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 1

readonly ALL=(fmt audit clippy test linux)
readonly LINUX=x86_64-unknown-linux-gnu

# Says why a check can't run. That is no failure on GitHub's runner, and one anywhere else.
missing() {
    if [[ -n "${GITHUB_ACTIONS:-}" ]]; then
        echo "ci.sh: SKIPPED on GitHub's runner: $1"
        return 0
    fi
    echo "ci.sh: $1" >&2
    return 1
}

check_fmt() { cargo fmt --all --check; }

check_audit() {
    if ! command -v cargo-audit >/dev/null; then
        missing "cargo-audit is not installed: cargo install cargo-audit --locked"
        return
    fi
    cargo audit
}

check_clippy() { cargo clippy --locked --workspace --all-targets -- -D warnings; }

check_test() { cargo test --locked --workspace; }

# The compiler of the newest Android NDK, which can make Linux objects.
ndk_tools() {
    local sdk
    for sdk in "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}" "$HOME/Android/sdk" "${LOCALAPPDATA:-}/Android/Sdk"; do
        [[ -n "$sdk" ]] || continue
        find "$(cygpath -u "$sdk")/ndk" -mindepth 5 -maxdepth 5 -path '*/prebuilt/windows-x86_64' 2>/dev/null
    done | sort -V | tail -n 1
}

# A lint links nothing, so the Linux libraries (sound, windows, controllers) need not be here: a stand-in for
# pkg-config says they are. C code in the crates is compiled, with the NDK's compiler and headers.
check_linux() {
    if [[ "$(uname -s)" == Linux ]]; then
        echo "ci.sh: this is Linux, so clippy is the Linux lint"
        return 0
    fi
    if [[ "${OS:-}" != Windows_NT ]]; then
        missing "the Linux lint runs from Windows or on Linux itself"
        return
    fi
    if ! rustup target list --installed | grep -q "^$LINUX"; then
        missing "the Linux target is not installed: rustup target add $LINUX"
        return
    fi
    local tools
    tools="$(ndk_tools)"
    if [[ -z "$tools" ]]; then
        missing "the Linux lint needs the Android NDK's compiler: sdkmanager 'ndk;28.2.13676358'"
        return
    fi
    tools="$(cygpath -m "$tools")"
    local include="$tools/sysroot/usr/include"
    local flags="--target=$LINUX --sysroot=$tools/sysroot -isystem $include -isystem $include/x86_64-linux-android"
    CC_x86_64_unknown_linux_gnu="$tools/bin/clang.exe" \
        CXX_x86_64_unknown_linux_gnu="$tools/bin/clang++.exe" \
        AR_x86_64_unknown_linux_gnu="$tools/bin/llvm-ar.exe" \
        CFLAGS_x86_64_unknown_linux_gnu="$flags" \
        CXXFLAGS_x86_64_unknown_linux_gnu="$flags" \
        PKG_CONFIG_x86_64_unknown_linux_gnu="$(cygpath -m "$PWD/scripts/pkg-config-stub.cmd")" \
        cargo clippy --locked --workspace --all-targets --target "$LINUX" -- -D warnings
}

wanted=("$@")
[[ ${#wanted[@]} -gt 0 ]] || wanted=("${ALL[@]}")
for name in "${wanted[@]}"; do
    if [[ " ${ALL[*]} " != *" $name "* ]]; then
        echo "ci.sh: there is no check called '$name'; there are: ${ALL[*]}" >&2
        exit 2
    fi
done

logs="$(mktemp -d)"
trap 'rm -rf "$logs"' EXIT
beside=()
failed=()
for name in "${wanted[@]}"; do
    if [[ "$name" == fmt || "$name" == audit ]]; then
        "check_$name" >"$logs/$name" 2>&1 &
        beside+=("$name:$!")
    fi
done
for name in "${wanted[@]}"; do
    if [[ "$name" != fmt && "$name" != audit ]]; then
        echo "== $name"
        "check_$name" || failed+=("$name")
    fi
done
for job in ${beside[@]+"${beside[@]}"}; do
    name="${job%%:*}"
    wait "${job#*:}" || failed+=("$name")
    echo "== $name"
    cat "$logs/$name"
done

if [[ ${#failed[@]} -gt 0 ]]; then
    echo "ci.sh: FAILED: ${failed[*]}" >&2
    exit 1
fi
echo "ci.sh: passed: ${wanted[*]}"
