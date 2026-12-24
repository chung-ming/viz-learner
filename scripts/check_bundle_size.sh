#!/usr/bin/env bash
set -euo pipefail

MAX_BYTES="${WASM_BUDGET_BYTES:-1550000}"
MAX_GZIP_BYTES="${WASM_GZIP_BUDGET_BYTES:-600000}"

wasm_file="$(find dist -maxdepth 1 -name '*_bg.wasm' | head -n 1)"
if [ -z "$wasm_file" ]; then
  echo "BUNDLE CHECK FAILED: no *_bg.wasm found in dist/. Run trunk build --release first." >&2
  exit 1
fi

size_bytes="$(wc -c < "$wasm_file" | tr -d ' ')"
size_kb="$((size_bytes / 1024))"
max_kb="$((MAX_BYTES / 1024))"

gzip_bytes="$(gzip -c "$wasm_file" | wc -c | tr -d ' ')"
gzip_kb="$((gzip_bytes / 1024))"
max_gzip_kb="$((MAX_GZIP_BYTES / 1024))"

if [ "$size_bytes" -gt "$MAX_BYTES" ]; then
  echo "BUNDLE CHECK FAILED: $wasm_file is ${size_kb} KB (${size_bytes} bytes), exceeding raw budget of ${max_kb} KB (${MAX_BYTES} bytes)." >&2
  exit 1
fi

if [ "$gzip_bytes" -gt "$MAX_GZIP_BYTES" ]; then
  echo "BUNDLE CHECK FAILED: $wasm_file is ${gzip_kb} KB gzipped (${gzip_bytes} bytes), exceeding gzip budget of ${max_gzip_kb} KB (${MAX_GZIP_BYTES} bytes)." >&2
  exit 1
fi

echo "bundle check passed: $wasm_file is ${size_kb} KB raw (${size_bytes}/${MAX_BYTES}) and ${gzip_kb} KB gzipped (${gzip_bytes}/${MAX_GZIP_BYTES})."
