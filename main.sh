#!/usr/bin/env bash
set -uo pipefail
./gitignore.sh
shopt -s checkwinsize
line() {
	if (( $# > 0 ))
		then printf '%s ' "$@"
		else printf '='
	fi
	args=$*
	if [[ $- == *i* ]]
		then width=$COLUMNS
		else width=50
	fi
	for ((i = (${#args} + 2); i < width; i++))
		do printf '='
	done
	printf '\n'
	eval "$*"
}
cmd=(
	'+nightly fmt'
	build
)
dirs=(logs)
rm -rf "${dirs[@]}" bash-lang
mkdir -p "${dirs[@]}"
for i in "${cmd[@]}"; do
	read -r -a args <<< "$i"
	cargo "${args[@]}" &> "logs/${args[-1]}.log"
done
ln -s target/debug/bash-lang bash-lang
find logs -empty -delete
# shellcheck disable=SC2034
src=src/main.in
# shellcheck disable=SC2016
line cat '"$src"'
# shellcheck disable=SC2016
line ./bash-lang '<' '"$src"'
line
