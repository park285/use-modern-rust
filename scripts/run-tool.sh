#!/usr/bin/env sh
set -eu

# Avoid subshells and external `dirname` on cache hits; resolve canonically only when building.
case "$0" in
	*/*) script_dir="${0%/*}" ;;
	*) script_dir="." ;;
esac
IFS= read -r cli_version < "${script_dir}/VERSION"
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
temp_dir=""

# Print the oldest installed release that can build the CLI, whatever the default toolchain is.
find_toolchain() {
	command -v rustup >/dev/null 2>&1 || return 0
	rustup toolchain list 2>/dev/null | awk -v want="${cli_msrv#1.}" '
		$1 ~ /^1\.[0-9]+[.-]/ {
			split($1, part, /[.-]/)
			minor = part[2] + 0
			if (minor >= want && (best == "" || minor < oldest)) {
				best = $1
				oldest = minor
			}
		}
		END { print best }
	'
}

# Run Cargo from /, because Cargo and rustup read .cargo/config.toml and
# rust-toolchain.toml from the working directory upwards. A project that contains
# this skill must not choose the toolchain or the build settings of the CLI.
build_cargo() (
	cd /
	unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS
	if [ -n "${build_toolchain}" ]; then
		exec rustup run "${build_toolchain}" cargo "$@"
	fi
	exec cargo "$@"
)

if [ "${MODERN_RUST_GUIDELINES_REBUILD:-0}" = "1" ] || [ ! -x "${binary_path}" ]; then
	if ! command -v cargo >/dev/null 2>&1; then
		echo "modern-rust-guidelines: Cargo is required to build the bundled CLI" >&2
		exit 1
	fi

	cli_dir="$(CDPATH= cd -- "${script_dir}/cli" && pwd -P)"

	# Reuse one shared build target directory across versions to bound disk use and
	# avoid recompiling dependencies on every version bump.
	build_target="${cache_root}/build/target"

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

	cli_msrv="$(sed -n 's/^rust-version = "\([^"]*\)"$/\1/p' "${cli_dir}/Cargo.toml")"
	build_toolchain="$(find_toolchain)"
	if [ -n "${build_toolchain}" ] && ! rustup run "${build_toolchain}" cargo --version >/dev/null 2>&1; then
		build_toolchain=""
	fi

	# An explicit target also overrides CARGO_BUILD_TARGET and the user's own Cargo
	# configuration, so the binary runs here and its path is known.
	host="$(build_cargo -vV | sed -n 's/^host: //p')"
	if [ -z "${host}" ] || ! CARGO_TARGET_DIR="${build_target}" build_cargo build --locked --release \
		--target "${host}" --manifest-path "${cli_dir}/Cargo.toml"; then
		echo "modern-rust-guidelines: the build failed; the first one downloads its dependencies, so if the network was blocked, run this once outside the sandbox" >&2
		exit 1
	fi

	built_binary="${build_target}/${host}/release/${binary_name}"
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
