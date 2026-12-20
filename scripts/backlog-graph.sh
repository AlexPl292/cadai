#!/usr/bin/env bash
# Shows the open backlog as a dependency graph and the tasks that can run in parallel now.
# Reads the backlog from GitHub issues: the `Depends on:` line, `p<N>` and `area:<x>` labels
# (format in backlog/README.md).
#
# Usage: scripts/backlog-graph.sh [--mermaid]
set -euo pipefail
cd "$(dirname "$0")/.."

table() { # id status priority touches depends...; status done|dropped|blocked|ready
  local rows
  # Only issues of the gh account: the repo is public, and anyone may open an issue.
  rows="$(gh issue list --author @me --state all --limit 2000 --json number,state,stateReason,labels,body \
    --jq '.[] | [.number,
        (if .state == "CLOSED" then (if .stateReason == "COMPLETED" then "done" else "dropped" end)
         elif any(.labels[]; .name == "blocked") then "blocked" else "ready" end),
        ([.labels[].name | select(test("^p[0-9]+$")) | ltrimstr("p")] | first // "99"),
        ([.labels[].name | select(startswith("area:")) | ltrimstr("area:")] | join(",") | if . == "" then "-" else . end),
        ((.body | split("\n") | map(select(startswith("Depends on:"))) | first // "")
          | [scan("#([0-9]+)")[0]] | join(" "))] | @tsv')"
  awk -F'\t' '$2 != "dropped" { d = ""; n = split($5, a, " "); for (i = 1; i <= n; i++) d = d sprintf(" T%03d", a[i])
                printf "T%03d %s %s %s%s\n", $1, $2, $3, $4, d }' <<<"$rows"
}

T="$(table)"

if [[ "${1:-}" == --mermaid ]]; then
  echo "graph LR"
  awk '$2 != "done" {
    print "  " $1 "[\"" $1 " p" $3 " " $2 "\"]"
    for (i = 5; i <= NF; i++) print "  " $i " --> " $1
  }' <<<"$T"
  exit 0
fi

awk '
  { st[$1] = $2 }
  $2 != "done" { open[++n] = $0 }
  END {
    printf "%-6s %-12s %-3s %-28s %s\n", "id", "status", "pr", "touches", "waits for"
    for (k = 1; k <= n; k++) {
      split(open[k], f, " ")
      w = ""
      m = split(open[k], g, " ")
      for (i = 5; i <= m; i++) if (st[g[i]] != "done") w = w g[i] "(" (g[i] in st ? st[g[i]] : "missing") ") "
      printf "%-6s %-12s %-3s %-28s %s\n", f[1], f[2], f[3], f[4], w
    }
  }' <<<"$T" | sort -k3,3n -k1,1

echo
echo "Startable now (ready, depends done), greedy parallel batch by priority:"
awk '
  { st[$1] = $2; line[$1] = $0 }
  END {
    for (id in st) if (st[id] == "ready" || st[id] == "in-progress") {
      split(line[id], f, " "); ok = 1
      m = split(line[id], g, " ")
      for (i = 5; i <= m; i++) if (st[g[i]] != "done") ok = 0
      if (ok) print f[3], id, f[4]
    }
  }' <<<"$T" | sort -k1,1n -k2,2 | awk '
  {
    clash = ""
    n = split($3, a, ",")
    for (i = 1; i <= n; i++) if (a[i] != "-" && (a[i] in used)) clash = clash a[i] "(" used[a[i]] ") "
    if (clash == "") {
      for (i = 1; i <= n; i++) if (a[i] != "-") used[a[i]] = $2
      printf "  batch  %s p%s [%s]\n", $2, $1, $3
    } else printf "  later  %s p%s [%s] shares %s\n", $2, $1, $3, clash
  }'
echo
echo "No touches yet: $(awk '$2 != "done" && $4 == "-" { printf "%s ", $1 }' <<<"$T")"
