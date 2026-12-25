#!/usr/bin/env sh
# 규칙마다 둔 probe가 규칙의 시작 버전에서 컴파일되고 직전 버전에서 실패하는지 확인한다.
set -eu

probes="$(CDPATH= cd -- "$(dirname -- "$0")/cli/probes" && pwd -P)"
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT

toolchains="$(sed -n 's/^\/\/ since 1\.\([0-9]*\),.*/\1/p' "${probes}"/*.rs | awk '{ print $1; print $1 - 1 }' | sort -nu)"
missing=""
for minor in ${toolchains}; do
	rustup run "1.${minor}.0" rustc --version >/dev/null 2>&1 || missing="${missing} 1.${minor}.0"
done
if [ -n "${missing}" ]; then
	echo "missing toolchains; install them, with RUSTUP_HOME set to keep yours unchanged:" >&2
	echo "for v in${missing}; do rustup toolchain install \$v --profile minimal; done" >&2
	exit 1
fi

compiles() {
	rustup run "1.$1.0" rustc --edition "$2" --crate-type lib --emit=metadata -A warnings \
		-o "${work}/probe" "$3" 2>"${work}/log"
}

failed=0
for probe in "${probes}"/*.rs; do
	name="$(basename "${probe}" .rs)"
	since="$(sed -n '1s/^\/\/ since 1\.\([0-9]*\), edition .*/\1/p' "${probe}")"
	edition="$(sed -n '1s/.*, edition //p' "${probe}")"
	if ! compiles "${since}" "${edition}" "${probe}"; then
		echo "${name}: does not compile on 1.${since}" >&2
		cat "${work}/log" >&2
		failed=1
	fi
	if compiles "$((since - 1))" "${edition}" "${probe}"; then
		echo "${name}: already compiles on 1.$((since - 1))" >&2
		failed=1
	fi
done
[ "${failed}" -eq 0 ] && echo "every rule starts at the release it states"
