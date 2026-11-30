#!/usr/bin/env bash
set -euo pipefail

sudo sysctl -w kernel.unprivileged_userns_clone=1
# Probe just this key. With pipefail, grep -q can SIGPIPE a full sysctl
# inventory and make a present key look absent.
if sudo sysctl -n kernel.apparmor_restrict_unprivileged_userns >/dev/null 2>&1; then
  sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0
fi
