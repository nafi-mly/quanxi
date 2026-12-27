#!/usr/bin/env bash
set -euo pipefail

fail=0

# R4: references must not contain todo!()
if git rev-parse --abbrev-ref HEAD 2>/dev/null | grep -q '^references$'; then
  if grep -rn 'todo!()' crates/ 2>/dev/null; then
    echo "FAIL: todo!() in references"
    fail=1
  fi
fi

# R5: dependency direction
if [ -d crates ]; then
  # backends/common must not import backend-specific
  if grep -rn 'use crate::backends::vulkan\|use crate::backends::cpu\|use crate::model' \
       crates/*/src/backends/common 2>/dev/null; then
    echo "FAIL: common imports backend-specific"
    fail=1
  fi
  # model must not import backends
  if grep -rn 'use crate::backends::vulkan\|use crate::backends::cpu' \
       crates/*/src/model 2>/dev/null; then
    echo "FAIL: model imports backend"
    fail=1
  fi
fi

exit $fail
