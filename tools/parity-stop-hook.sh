#!/usr/bin/env bash
# Antigravity Stop hook: blocks premature completion while active chunk parity < 100%.
# Escape hatch: touch .parity-pause-ok when pausing intentionally at a checkpoint.
set -u
if [[ -f ".parity-pause-ok" ]] || [[ ! -x "./tools/parity-gate" ]]; then
  exit 0
fi
export BLOOD_NO_VERDICT_CACHE=1
ACTIVE_MS="${BLOODCELL_ACTIVE_MILESTONE:-current}"
OUT=$(./tools/parity-gate --quick-status --milestone "${ACTIVE_MS}" 2>&1)
RC=$?
if [[ $RC -eq 0 ]]; then
  exit 0
fi
python3 - "$OUT" <<'PY'
import json, sys
msg = sys.argv[1][-1500:]
print(json.dumps({
    "decision": "block",
    "reason": "Milestone parity gate is not 100% green yet. Fix remaining mismatches or create .parity-pause-ok if pausing intentionally:\n" + msg
}))
PY
exit 0
