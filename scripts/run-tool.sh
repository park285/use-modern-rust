#!/usr/bin/env sh
set -eu

script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"
cli_dir="${script_dir}/cli"
cli_version="$(sed -n '1p' "${script_dir}/VERSION")"
binary_name="modern-rust-guidelines"

if [ -n "${XDG_CACHE_HOME:-}" ]; then
	cache_root="${XDG_CACHE_HOME}/modern-rust-guidelines"
elif [ -n "${HOME:-}" ]; then
	cache_root="${HOME}/.cache/modern-rust-guidelines"
else
	echo "modern-rust-guidelines: HOME or XDG_CACHE_HOME must be set" >&2
	exit 1
fi

install_dir="${cache_root}/${cli_version}"
binary_path="${install_dir}/${binary_name}"
build_target="${cache_root}/build/${cli_version}/target"
temp_dir=""
cli_msrv="$(sed -n 's/^rust-version = "\([^"]*\)"$/\1/p' "${cli_dir}/Cargo.toml")"

resolve_msrv_toolchain() {
	command -v rustup >/dev/null 2>&1 || return 1
	rustup toolchain list 2>/dev/null | awk -v want="${cli_msrv}" '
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

# Prefer an installed CLI-MSRV toolchain when the default toolchain is older.
build_cargo() {
	msrv_toolchain="$(resolve_msrv_toolchain || true)"
	if [ -n "${msrv_toolchain}" ] && rustup run "${msrv_toolchain}" cargo --version >/dev/null 2>&1; then
		rustup run "${msrv_toolchain}" cargo "$@"
	else
		cargo "$@"
	fi
}

if [ "${MODERN_RUST_GUIDELINES_REBUILD:-0}" = "1" ] || [ ! -x "${binary_path}" ]; then
	if ! command -v cargo >/dev/null 2>&1; then
		echo "modern-rust-guidelines: Cargo is required to build the bundled CLI" >&2
		exit 1
	fi

	# Fall back to a per-run temporary directory when a sandbox blocks cache writes.
	if ! mkdir -p "${install_dir}" "${build_target}" 2>/dev/null || [ ! -w "${install_dir}" ] || [ ! -w "${build_target}" ]; then
		if ! temp_dir="$(mktemp -d "${TMPDIR:-/tmp}/modern-rust-guidelines.XXXXXX")"; then
			echo "modern-rust-guidelines: neither ${cache_root} nor a temporary directory is writable; run this once outside the sandbox" >&2
			exit 1
		fi
		trap 'rm -rf "${temp_dir}"' EXIT
		trap 'exit 1' HUP INT TERM
		install_dir="${temp_dir}"
		binary_path="${install_dir}/${binary_name}"
		build_target="${temp_dir}/target"
	fi

	echo "modern-rust-guidelines: building ${cli_version} into ${install_dir}" >&2

	if ! (cd "${cli_dir}" && CARGO_TARGET_DIR="${build_target}" build_cargo build --locked --release); then
		echo "modern-rust-guidelines: the build failed; the first one downloads its dependencies, so if the network was blocked, run this once outside the sandbox" >&2
		exit 1
	fi

	built_binary="${build_target}/release/${binary_name}"
	if [ ! -x "${built_binary}" ]; then
		echo "modern-rust-guidelines: Cargo did not produce ${binary_name}" >&2
		exit 1
	fi

	actual_version="$("${built_binary}" --version 2>/dev/null || true)"
	if [ "${actual_version}" != "${cli_version}" ]; then
		echo "modern-rust-guidelines: built ${actual_version:-unknown version}, want ${cli_version}" >&2
		exit 1
	fi

	cp "${built_binary}" "${binary_path}.tmp.$$"
	mv "${binary_path}.tmp.$$" "${binary_path}"
fi

if [ -n "${temp_dir}" ]; then
	"${binary_path}" "$@"
	exit
fi

exec "${binary_path}" "$@"
