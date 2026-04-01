#!/usr/bin/env bash
set -uo pipefail
printf '%s\n' \
	'/target/*' \
	!/target/{debug,release} \
	/target/{debug,release}/\* \
	!/target/{debug,release}/bash-lang \
	> .gitignore
