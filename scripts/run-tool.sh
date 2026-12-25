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

# 기본 툴체인이 CLI의 MSRV보다 낮을 수 있으므로 설치된 MSRV 툴체인을 우선 사용한다.
build_cargo() {
	if rustup run "${cli_msrv}" cargo --version >/dev/null 2>&1; then
		rustup run "${cli_msrv}" cargo "$@"
	else
		cargo "$@"
	fi
}

if [ ! -x "${binary_path}" ]; then
	if ! command -v cargo >/dev/null 2>&1; then
		echo "modern-rust-guidelines: Cargo is required to build the bundled CLI" >&2
		exit 1
	fi

	# 샌드박스가 사용자 캐시 쓰기를 막으면 임시 디렉터리에 빌드하고, 실행이 끝나면 지운다.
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

	# 의존성을 아직 내려받지 않았을 때만 네트워크를 쓴다.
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
