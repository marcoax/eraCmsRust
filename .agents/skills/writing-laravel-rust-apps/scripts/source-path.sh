#!/usr/bin/env sh
# Prints the source directories of the framework crates this app builds with, or of the crates named as arguments.
set -eu

host=$(rustc -vV | awk '/^host:/ { print $2 }')

meta=$(cargo metadata --format-version 1 --offline --filter-platform "$host" 2>/dev/null || cargo metadata --format-version 1 --filter-platform "$host")

printf '%s' "$meta" | python3 -c '
import json, os, sys
meta = json.load(sys.stdin)
wanted = sys.argv[1:]
found = {}
for pkg in meta["packages"]:
    name = pkg["name"]
    if pkg["id"] in meta["workspace_members"]:
        continue
    if name in wanted or (not wanted and name.startswith("laravel-rust")):
        found.setdefault(name, []).append(os.path.join(os.path.dirname(pkg["manifest_path"]), "src"))
for name in sorted(found):
    print("\n".join(found[name]))
missing = [name for name in wanted if name not in found]
if missing or not found:
    sys.exit("not found in cargo metadata: " + ", ".join(missing or ["laravel-rust"]))
' "$@"
