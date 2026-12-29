#!/usr/bin/env sh
# Verify that every rule works at its stated release/Edition and fails one step earlier.
#
#   check-rule-versions.sh [--verbose] [RULE_ID...]
#   check-rule-versions.sh --toolchains [RULE_ID...]   print the releases to install
set -eu

script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"
probes="${script_dir}/cli/probes"
examples="${script_dir}/examples/src"
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT

# Rule ID, the first Cargo minor release that passes, and the check. A unit test in
# rules.rs requires a line for the release of each `cargo_` rule and for its MSRV floor.
cargo_checks="
cargo_trim_paths 101 trim_paths
cargo_unused_dependencies 100 unused_dependencies
cargo_unused_dependencies 79 lints_cargo_table
cargo_min_publish_age 100 min_publish_age
cargo_build_warnings 97 build_warnings
cargo_msrv_resolver 84 resolver_config
cargo_msrv_resolver 84 resolver_manifest
cargo_lints_table 74 lints_table
"

verbose=0
list_toolchains=0
case "${1:-}" in
	--verbose)
		verbose=1
		shift
		;;
	--toolchains)
		list_toolchains=1
		shift
		;;
esac

resolve_toolchain() {
	want="1.$1"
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

previous_edition() {
	case "$1" in
		2024) echo 2021 ;;
		2021) echo 2018 ;;
		2018) echo 2015 ;;
		*) echo "" ;;
	esac
}

selected_probes=""
selected_cargo_checks=""

if [ "$#" -eq 0 ]; then
	for probe in "${probes}"/*.rs; do
		selected_probes="${selected_probes} ${probe}"
	done
	selected_cargo_checks="${cargo_checks}"
else
	for id in "$@"; do
		checks="$(printf '%s\n' "${cargo_checks}" | awk -v id="${id}" '$1 == id')"
		if [ -n "${checks}" ]; then
			selected_cargo_checks="${selected_cargo_checks}
${checks}"
		elif [ -f "${probes}/${id}.rs" ]; then
			selected_probes="${selected_probes} ${probes}/${id}.rs"
		else
			echo "unknown probe or Cargo rule: ${id}" >&2
			exit 1
		fi
	done
fi

needed="$(
	for probe in ${selected_probes}; do
		sed -n '1s/^\/\/ since 1\.\([0-9]*\),.*/\1/p' "${probe}"
	done
	printf '%s\n' "${selected_cargo_checks}" | awk 'NF { print $2 }'
)"
needed="$(printf '%s\n' "${needed}" | awk '{ print $1; print $1 - 1 }' | sort -nu)"

if [ "${list_toolchains}" -eq 1 ]; then
	printf '1.%s\n' ${needed}
	exit 0
fi

missing=""
for minor in ${needed}; do
	if [ -z "$(resolve_toolchain "${minor}")" ]; then
		missing="${missing} 1.${minor}"
	fi
done
if [ -n "${missing}" ]; then
	echo "missing toolchains; install them, with RUSTUP_HOME set to keep yours unchanged:" >&2
	echo "for v in${missing}; do rustup toolchain install \$v --profile minimal; done" >&2
	exit 1
fi

compiles() {
	tc="$(resolve_toolchain "$1")"
	rustup run "${tc}" rustc --edition "$2" --crate-type lib --emit=metadata -A warnings \
		-o "${work}/probe" "$3" 2>"${work}/log"
}

report_rejection() {
	if [ "${verbose}" -eq 1 ]; then
		reason="$(grep -m 1 '^error' "${work}/log" || true)"
		echo "  rejected on $1: ${reason:-see stderr}"
	fi
}

failed=0
for probe in ${selected_probes}; do
	name="$(basename "${probe}" .rs)"
	since="$(sed -n '1s/^\/\/ since 1\.\([0-9]*\), edition .*/\1/p' "${probe}")"
	edition="$(sed -n '1s/.*, edition //p' "${probe}")"
	if ! compiles "${since}" "${edition}" "${probe}"; then
		echo "${name}: does not compile on 1.${since} (edition ${edition})" >&2
		cat "${work}/log" >&2
		failed=1
	fi
	example="${examples}/${name}.rs"
	if [ -f "${example}" ]; then
		example_edition="${edition}"
		case "${name}" in
			core_error|integer_format_into) [ "${example_edition}" = "2015" ] && example_edition="2018" ;;
		esac
		if ! compiles "${since}" "${example_edition}" "${example}"; then
			echo "${name}: example does not compile on 1.${since} (edition ${example_edition})" >&2
			cat "${work}/log" >&2
			failed=1
		fi
	fi
	if compiles "$((since - 1))" "${edition}" "${probe}"; then
		echo "${name}: already compiles on 1.$((since - 1)) (edition ${edition})" >&2
		failed=1
	elif grep -q "unknown edition" "${work}/log"; then
		echo "${name}: 1.$((since - 1)) rejected --edition ${edition} before testing the feature" >&2
		cat "${work}/log" >&2
		failed=1
	else
		report_rejection "${name} on 1.$((since - 1))"
	fi

	older_edition="$(previous_edition "${edition}")"
	if [ -n "${older_edition}" ]; then
		if compiles "${since}" "${older_edition}" "${probe}"; then
			echo "${name}: already compiles on edition ${older_edition} (1.${since})" >&2
			failed=1
		else
			report_rejection "${name} on edition ${older_edition}"
		fi
	fi
done

# Write a package: extra `[package]` keys, then other tables, then the library source.
package() {
	pkg="$(mktemp -d "${work}/package.XXXXXX")"
	mkdir -p "${pkg}/src" "${pkg}/.cargo"
	printf '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2021"\n%s\n[workspace]\n%s\n' "$1" "$2" >"${pkg}/Cargo.toml"
	printf '%s\n' "${3:-}" >"${pkg}/src/lib.rs"
}

# Write a dependency below the package: directory, name, version, and rust-version.
dependency() {
	mkdir -p "${pkg}/$1/src"
	printf '[package]\nname = "%s"\nversion = "%s"\nedition = "2021"\nrust-version = "%s"\n' "$2" "$3" "$4" >"${pkg}/$1/Cargo.toml"
	: >"${pkg}/$1/src/lib.rs"
	echo '{"files":{}}' >"${pkg}/$1/.cargo-checksum.json"
}

run_cargo() {
	minor="$1"
	shift
	(cd "${pkg}" && CARGO_TARGET_DIR="${work}/target-${minor}" \
		rustup run "$(resolve_toolchain "${minor}")" cargo "$@" --offline) >"${work}/log" 2>&1
}

check_trim_paths() {
	package '' '[profile.release]
trim-paths = "object"'
	run_cargo "$1" check
}

# Cargo reports the dependency for an MSRV of 1.79 and stays silent for 1.78.
check_unused_dependencies() {
	for msrv in 1.79 1.78; do
		package "rust-version = \"${msrv}\"" '[dependencies]
unused = { path = "unused" }'
		dependency unused unused 1.0.0 1.60
		run_cargo "$1" check || return 1
		if grep -q 'unused dependency' "${work}/log"; then
			[ "${msrv}" = 1.79 ] || return 1
		else
			[ "${msrv}" = 1.78 ] || return 1
		fi
	done
}

check_lints_cargo_table() {
	package '' '[lints.cargo]
unused_dependencies = "warn"'
	run_cargo "$1" check
}

# An offline check cannot see publish times, so this only shows that Cargo reads the key.
check_min_publish_age() {
	package '' '[dependencies]
unavailable = "1"'
	printf '[registry]\nglobal-min-publish-age = "invalid"\n' >"${pkg}/.cargo/config.toml"
	run_cargo "$1" generate-lockfile && return 1
	grep -q 'invalid value for .registry.global-min-publish-age' "${work}/log"
}

check_build_warnings() {
	package '' '' 'fn unused() {}'
	run_cargo "$1" check || return 1
	CARGO_BUILD_WARNINGS=deny run_cargo "$1" check && return 1
	return 0
}

# Succeed when Cargo prefers the older release that supports the declared MSRV.
selects_msrv_release() {
	dependency vendor/picked-1.0.0 picked 1.0.0 1.60
	dependency vendor/picked-1.1.0 picked 1.1.0 1.90
	printf '[source.crates-io]\nreplace-with = "vendored"\n[source.vendored]\ndirectory = "vendor"\n%s\n' "$2" >"${pkg}/.cargo/config.toml"
	run_cargo "$1" generate-lockfile || return 1
	grep -A 1 'name = "picked"' "${pkg}/Cargo.lock" | grep -q 'version = "1.0.0"'
}

check_resolver_config() {
	package 'rust-version = "1.60"' '[dependencies]
picked = "1"'
	selects_msrv_release "$1" '[resolver]
incompatible-rust-versions = "fallback"'
}

check_resolver_manifest() {
	package 'rust-version = "1.60"
resolver = "3"' '[dependencies]
picked = "1"'
	selects_msrv_release "$1" ''
}

# Cargo before 1.74 accepts the table with a warning and applies no level.
check_lints_table() {
	package '' '[lints.rust]
dead_code = "forbid"' 'fn unused() {}'
	run_cargo "$1" check && return 1
	grep -q 'function .unused. is never used' "${work}/log"
}

while read -r name since check; do
	[ -n "${name}" ] || continue
	if ! "check_${check}" "${since}"; then
		echo "${name}: ${check} fails on Cargo 1.${since}" >&2
		cat "${work}/log" >&2
		failed=1
	fi
	if "check_${check}" "$((since - 1))"; then
		echo "${name}: ${check} already passes on Cargo 1.$((since - 1))" >&2
		failed=1
	elif [ "${verbose}" -eq 1 ]; then
		echo "  ${name}: ${check} fails on Cargo 1.$((since - 1)): $(grep -m 1 '^error' "${work}/log" || echo 'no effect')"
	fi
done <<EOF
${selected_cargo_checks}
EOF

[ "${failed}" -eq 0 ] && echo "every checked rule starts at the release and edition it states"
exit "${failed}"
