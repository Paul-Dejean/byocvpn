#!/usr/bin/env bash
set -euo pipefail

SHIPPED_PACKAGES=(ui byocvpn_cli byocvpn_daemon)
TEST_ONLY_PATTERN='byocvpn_infra_test_support |byocvpn_[a-z_]+ .*\[.*test-util'

status=0
for package in "${SHIPPED_PACKAGES[@]}"; do
    dependency_tree=$(cargo tree --locked --package "$package" --edges normal,build --target all --format '{p} [{f}]')
    if matches=$(grep -E "$TEST_ONLY_PATTERN" <<<"$dependency_tree"); then
        echo "error: $package ships test-only code:"
        echo "$matches" | sort -u
        status=1
    fi
done
exit "$status"
