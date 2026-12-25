#!/usr/bin/env sh
# Test the CLI and the examples crate on each crate's declared rust-version.
set -eu

script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"
cache_root="${XDG_CACHE_HOME:-${HOME}/.cache}/modern-rust-guidelines"

resolve_toolchain() {
	want="${1%.0}"
	rustup toolchain list | awk -v want="${want}" '
		{
			name = $1
			sub(/-.*/, "", name)
			if (name == want || index(name, want ".") == 1) {
				print $1
				exit
			}
		}
	'
}

for crate in cli examples; do
	declared="$(sed -n 's/^rust-version = "\([^"]*\)"$/\1/p' "${script_dir}/${crate}/Cargo.toml")"
	toolchain="$(resolve_toolchain "${declared}")"
	if [ -z "${toolchain}" ] || ! rustup run "${toolchain}" cargo --version >/dev/null 2>&1; then
		echo "modern-rust-guidelines: install Rust ${declared} first: rustup toolchain install ${declared} --profile minimal" >&2
		exit 1
	fi
	echo "modern-rust-guidelines: testing scripts/${crate} on Rust ${toolchain}" >&2
	(
		cd "${script_dir}/${crate}"
		CARGO_TARGET_DIR="${cache_root}/validation/${crate}-${declared}" \
			rustup run "${toolchain}" cargo test --locked
	)
done
