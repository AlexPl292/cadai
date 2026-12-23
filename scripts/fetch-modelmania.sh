#!/usr/bin/env bash
# Downloads the ModelMania drawings listed in bench/modelmania/manifest.json into
# bench/modelmania/data/<year>/ (gitignored: DS SolidWorks material, keep it local).
# Usage: scripts/fetch-modelmania.sh [--dry-run] [--force] [year ...]   (default: every year)
#   --dry-run  print "<url> -> <local path>" per drawing, download nothing
#   --force    download again even if the local file exists
# Env: MODELMANIA_MANIFEST, MODELMANIA_DATA override the manifest and the data dir.
set -euo pipefail
cd "$(dirname "$0")/.."

manifest="${MODELMANIA_MANIFEST:-bench/modelmania/manifest.json}"
data="${MODELMANIA_DATA:-bench/modelmania/data}"
dry=0
force=0
years=()
for a in "$@"; do
  case "$a" in
    --dry-run) dry=1 ;;
    --force) force=1 ;;
    -*) echo "fetch-modelmania: unknown option '$a'; use --dry-run, --force, or a year" >&2; exit 2 ;;
    *) years+=("$a") ;;
  esac
done

command -v jq >/dev/null || { echo "fetch-modelmania: needs jq (brew install jq)" >&2; exit 1; }

known="$(jq -r '.years[].year' "$manifest")"
for y in ${years[@]+"${years[@]}"}; do
  if ! grep -qx "$y" <<<"$known"; then
    echo "fetch-modelmania: year '$y' is not in $manifest (years: $(head -1 <<<"$known")..$(tail -1 <<<"$known"))" >&2
    exit 2
  fi
done
filter="$(printf '%s\n' ${years[@]+"${years[@]}"} | jq -R 'select(length > 0) | tonumber' | jq -s .)"

plan="$(jq -r --argjson only "$filter" '
  .years[]
  | select(($only | length) == 0 or (.year as $y | $only | index($y)))
  | .year as $y
  | (.sources.drawings // [])[]
  | "\(.url)\t\($y)\t\(.file)"' "$manifest")"

failed=0
while IFS=$'\t' read -r url year file; do
  [ -n "${url:-}" ] || continue
  dest="$data/$year/$file"
  if [ "$dry" = 1 ]; then
    echo "$url -> $dest"
    continue
  fi
  if [ -s "$dest" ] && [ "$force" = 0 ]; then
    echo "skip  $dest (exists)"
    continue
  fi
  mkdir -p "$(dirname "$dest")"
  if ! curl -fsSL --retry 2 -o "$dest.part" "$url"; then
    rm -f "$dest.part"
    echo "FAIL  $dest: download failed from $url" >&2
    failed=$((failed + 1))
    continue
  fi
  # Hosts may answer 200 with an HTML page (login, quota, virus-scan notice) instead of the file.
  # LC_ALL=C: under a UTF-8 locale, BSD tr stops on the binary bytes of a PDF or image.
  head="$(head -c 512 "$dest.part" | LC_ALL=C tr -d '\0' | LC_ALL=C tr '[:upper:]' '[:lower:]')"
  if [[ "$head" == *"<!doctype html"* || "$head" == *"<html"* ]]; then
    rm -f "$dest.part"
    echo "FAIL  $dest: $url returned an HTML page, not a drawing; the link may need a login or have moved" >&2
    failed=$((failed + 1))
    continue
  fi
  mv "$dest.part" "$dest"
  echo "ok    $dest"
done <<<"$plan"

if [ "$failed" -gt 0 ]; then
  echo "fetch-modelmania: $failed download(s) failed; the URLs in $manifest may have moved" >&2
  exit 1
fi
