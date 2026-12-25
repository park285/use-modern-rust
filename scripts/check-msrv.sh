#!/usr/bin/env sh
set -eu

script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"
cli_dir="${script_dir}/cli"
manifest_path="${cli_dir}/Cargo.toml"

declared_msrv="$(sed -n 's/^rust-version = "\([^"]*\)"$/\1/p' "${manifest_path}")"
if [ -z "${declared_msrv}" ]; then
	echo "modern-rust-guidelines: Cargo.toml must declare one simple rust-version" >&2
	exit 1
fi

case "${declared_msrv}" in
	*.*.*) msrv_toolchain="${declared_msrv}" ;;
	*.*) msrv_toolchain="${declared_msrv}.0" ;;
	*)
		echo "modern-rust-guidelines: unsupported rust-version ${declared_msrv}" >&2
		exit 1
		;;
esac

if ! command -v rustup >/dev/null 2>&1; then
	echo "modern-rust-guidelines: rustup is required for the MSRV gate" >&2
	exit 1
fi

if ! rustup run "${msrv_toolchain}" rustc --version >/dev/null 2>&1; then
	echo "modern-rust-guidelines: Rust ${msrv_toolchain} is not installed" >&2
	echo "install it explicitly with: rustup toolchain install ${msrv_toolchain} --profile minimal" >&2
	exit 1
fi

echo "modern-rust-guidelines: validating declared CLI MSRV with installed Rust ${msrv_toolchain}" >&2

if [ -n "${XDG_CACHE_HOME:-}" ]; then
	cache_root="${XDG_CACHE_HOME}/modern-rust-guidelines"
elif [ -n "${HOME:-}" ]; then
	cache_root="${HOME}/.cache/modern-rust-guidelines"
else
	echo "modern-rust-guidelines: HOME or XDG_CACHE_HOME must be set" >&2
	exit 1
fi

msrv_target="${cache_root}/validation/msrv-${msrv_toolchain}/target"
mkdir -p "${msrv_target}"

(
	cd "${cli_dir}"
	CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="${msrv_target}" \
		rustup run "${msrv_toolchain}" cargo test --locked --offline
)
