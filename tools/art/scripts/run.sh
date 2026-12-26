#!/bin/bash
# One render at a time, stopped if it hangs. BLENDER is Blender 5.3's program.
cd "$(dirname "$0")" && mkdir -p ../out/names; f=$1; shift
timeout "${LIMIT:-110}" "${BLENDER:-blender}" -b --factory-startup --offline-mode -P "$f" -- "$@" 2>&1 | grep -E "Error|error|Traceback|File \"|line |Saved|GATES|real" | grep -v HIP
