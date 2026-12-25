#!/usr/bin/env sh
# CLI와 예제를 각자 선언한 rust-version으로 시험한다.
set -eu

script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"
cache_root="${XDG_CACHE_HOME:-${HOME}/.cache}/modern-rust-guidelines"

for crate in cli examples; do
	toolchain="$(sed -n 's/^rust-version = "\([^"]*\)"$/\1/p' "${script_dir}/${crate}/Cargo.toml")"
	if ! rustup run "${toolchain}" cargo --version >/dev/null 2>&1; then
		echo "modern-rust-guidelines: install Rust ${toolchain} first: rustup toolchain install ${toolchain} --profile minimal" >&2
		exit 1
	fi
	echo "modern-rust-guidelines: testing scripts/${crate} on Rust ${toolchain}" >&2
	(
		cd "${script_dir}/${crate}"
		CARGO_TARGET_DIR="${cache_root}/validation/${crate}-${toolchain}" \
			rustup run "${toolchain}" cargo test --locked
	)
done
