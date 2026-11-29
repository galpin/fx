#!/usr/bin/env bash
# Creates a private GitHub repository for trying fx end to end, as tests/sandbox/README.md describes:
# a small Python app with a known bug, fx's labels, and four issues to work through. Run it from
# anywhere with gh signed in: bash tests/sandbox/setup.sh [name], which makes ./<name>, default
# fx-sandbox. Delete the repository afterwards with: gh repo delete <name>
set -euo pipefail
name=${1:-fx-sandbox}
fx="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../plugin/scripts" && pwd)/fx.sh"
[[ ! -e $name ]] || { echo "./$name already exists; pass another name" >&2; exit 1; }
gh auth status >/dev/null 2>&1 || { echo "gh is not signed in; run: gh auth login" >&2; exit 1; }

mkdir "$name" && cd "$name"
git init -q -b main
cat >AGENTS.md <<'MD'
# pager

Splits a list into pages. Check a change with: python3 -m unittest
MD
cat >README.md <<'MD'
# pager

Splits a list into pages, and counts the pagse.
MD
cat >pager.py <<'PY'
def page(items, number, size):
    start = (number - 1) * size
    return items[start:start + size]


def page_count(items, size):
    return len(items) // size
PY
cat >test_pager.py <<'PY'
import unittest

from pager import page, page_count


class PagerTest(unittest.TestCase):
    def test_second_page(self):
        self.assertEqual(page([1, 2, 3, 4, 5], 2, 2), [3, 4])

    def test_exact_pages(self):
        self.assertEqual(page_count([1, 2, 3, 4, 5, 6], 3), 2)
PY
git add -A && git commit -q -m "feat: split a list into pages"
gh repo create "$name" --private --source . --push >/dev/null
echo "created $(gh repo view --json url --jq .url)"

if command -v openspec >/dev/null; then
    openspec init
    git add -A && git commit -q -m "chore: set up OpenSpec" && git push -q
else
    echo "openspec isn't installed, so fx works here without proposals; to try them, install it and run openspec init here" >&2
fi
bash "$fx" init

gh issue create --title "page_count misses the last page" --body \
    "page_count([1, 2, 3, 4, 5, 6, 7], 3) says 2, but there are 3 pages: the last one has a single item." >/dev/null
gh issue create --title "Show which page you are on" --body \
    "I'd like a function that describes a page as 'page 2 of 5', for a list, a page number and a page size." >/dev/null
gh issue create --title "make paging better" --body "paging is annoying" >/dev/null
gh issue create --title "Typo in the README" --body "The README says pagse." >/dev/null
echo "filed four issues; follow tests/sandbox/README.md from step 2"
