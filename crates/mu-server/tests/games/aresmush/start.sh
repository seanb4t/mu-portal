#!/bin/bash
# Starts Redis, builds a fresh database (rake init + initmigrations, as upstream
# bin/install does), then runs the game in the foreground.
set -euo pipefail

redis-server /home/ares/redis.conf
# Redis forks and logs to a file, so a failed start shows only in that file.
tries=150
until redis-cli ping >/dev/null 2>&1 || redis-cli ping 2>&1 | grep -q NOAUTH; do
  tries=$((tries - 1))
  if [ "$tries" -eq 0 ]; then
    echo "Redis did not start within 30 seconds" >&2
    cat /tmp/redis.log >&2
    exit 1
  fi
  sleep 0.2
done

cd /home/ares/aresmush
bundle exec rake init
bundle exec rake initmigrations
exec bundle exec rake startares
