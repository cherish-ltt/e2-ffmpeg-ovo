#!/usr/bin/env bash
set -euo pipefail

if rg -n 'TODO|FIXME|XXX|todo!\(|unimplemented!\(' \
  --glob '!node_modules/**' \
  --glob '!src-tauri/target/**' \
  --glob '!dist/**' \
  --glob '!package-lock.json' \
  --glob '!ffmpeg-*.tar.xz' \
  --glob '!scripts/**' \
  .; then
  echo "检测到 TODO/FIXME/XXX 或未实现宏，请完成后再提交。"
  exit 1
fi

echo "未发现 TODO/FIXME/XXX 或未实现宏。"
