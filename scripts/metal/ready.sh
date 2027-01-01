set -eu
while true; do
  level=$(sysctl -n kern.memorystatus_level)
  pressure=$(sysctl -n kern.memorystatus_vm_pressure_level)
  echo "$(date -u '+%Y-%m-%dT%H:%M:%SZ') level=$level pressure=$pressure"
  if test "$pressure" != 1; then count=0; sleep 5; continue; fi
  if test "$level" -ge 66; then count=$(("${count:-0}"+1)); else count=0; fi
  if test "$count" -ge 4; then exit 0; fi
  sleep 3
done
exit 2
