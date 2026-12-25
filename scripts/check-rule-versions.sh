#!/usr/bin/env sh
# Verify that every rule compiles at its stated release/Edition and fails one step earlier.
set -eu

probes="$(CDPATH= cd -- "$(dirname -- "$0")/cli/probes" && pwd -P)"
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT

verbose=0
if [ "${1:-}" = "--verbose" ]; then
	verbose=1
	shift
fi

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
check_cargo_trim_paths=0
check_cargo_lints_table=0

if [ "$#" -eq 0 ]; then
	for probe in "${probes}"/*.rs; do
		selected_probes="${selected_probes} ${probe}"
	done
	check_cargo_trim_paths=1
	check_cargo_lints_table=1
else
	for id in "$@"; do
		case "${id}" in
			cargo_trim_paths) check_cargo_trim_paths=1 ;;
			cargo_lints_table) check_cargo_lints_table=1 ;;
			*)
				if [ ! -f "${probes}/${id}.rs" ]; then
					echo "unknown probe or Cargo manifest rule: ${id}" >&2
					exit 1
				fi
				selected_probes="${selected_probes} ${probes}/${id}.rs"
				;;
		esac
	done
fi

needed=""
for probe in ${selected_probes}; do
	minor="$(sed -n '1s/^\/\/ since 1\.\([0-9]*\),.*/\1/p' "${probe}")"
	needed="${needed} ${minor} $((minor - 1))"
done
[ "${check_cargo_trim_paths}" -eq 1 ] && needed="${needed} 101 100"
[ "${check_cargo_lints_table}" -eq 1 ] && needed="${needed} 74 73"

missing=""
for minor in $(printf '%s\n' ${needed} | sort -nu); do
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

check_cargo_manifest() {
	name="$1"
	since="$2"
	manifest_extra="$3"
	pkg="${work}/${name}"
	mkdir -p "${pkg}/src"
	printf 'pub fn ok() {}\n' >"${pkg}/src/lib.rs"
	printf '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n%s\n' "${manifest_extra}" >"${pkg}/Cargo.toml"

	tc_since="$(resolve_toolchain "${since}")"
	tc_prev="$(resolve_toolchain "$((since - 1))")"
	if ! CARGO_TARGET_DIR="${work}/target-${since}" rustup run "${tc_since}" cargo check --offline --manifest-path "${pkg}/Cargo.toml" >"${work}/log" 2>&1; then
		echo "${name}: cargo check failed on 1.${since}" >&2
		cat "${work}/log" >&2
		failed=1
	fi
	if CARGO_TARGET_DIR="${work}/target-prev" rustup run "${tc_prev}" cargo check --offline --manifest-path "${pkg}/Cargo.toml" >"${work}/log" 2>&1; then
		echo "${name}: cargo check already succeeded on 1.$((since - 1))" >&2
		failed=1
	else
		report_rejection "${name} on Cargo 1.$((since - 1))"
	fi
}

if [ "${check_cargo_trim_paths}" -eq 1 ]; then
	check_cargo_manifest "cargo_trim_paths" 101 '[profile.release]
trim-paths = "object"'
fi
if [ "${check_cargo_lints_table}" -eq 1 ]; then
	check_cargo_manifest "cargo_lints_table" 74 '[lints.rust]
unsafe_code = "forbid"'
fi

[ "${failed}" -eq 0 ] && echo "every checked rule starts at the release and edition it states"
exit "${failed}"
