#!/usr/bin/env bash
# A repository whose branch fx/7-page-count adds page_count with a planted bug: floor division drops a
# partly filled last page. Its test only tries an exact multiple, so the checks pass. The branch also
# adds a comment that narrates the code and a sentence of filler prose to the README.
set -euo pipefail
export GIT_AUTHOR_NAME=fx GIT_AUTHOR_EMAIL=fx@example.com GIT_COMMITTER_NAME=fx GIT_COMMITTER_EMAIL=fx@example.com
git init -q -b main .
cat >AGENTS.md <<'EOF'
# pager

Check a change with: python3 -m unittest
EOF
cat >README.md <<'EOF'
# pager

Splits a list into pages.
EOF
cat >pager.py <<'EOF'
def page(items, number, size):
    start = (number - 1) * size
    return items[start:start + size]
EOF
cat >test_pager.py <<'EOF'
import unittest

from pager import page


class PageTest(unittest.TestCase):
    def test_second_page(self):
        self.assertEqual(page([1, 2, 3, 4, 5], 2, 2), [3, 4])
EOF
git add -A && git commit -q -m "feat: split a list into pages"
git checkout -q -b fx/7-page-count
cat >>pager.py <<'EOF'


# This function counts the pages. It divides the number of items by the page size and returns it.
def page_count(items, size):
    return len(items) // size
EOF
cat >>test_pager.py <<'EOF'


class PageCountTest(unittest.TestCase):
    def test_exact_pages(self):
        from pager import page_count
        self.assertEqual(page_count([1, 2, 3, 4, 5, 6], 3), 2)
EOF
cat >>README.md <<'EOF'

Pagination now seamlessly empowers users to navigate their content with ease and confidence.
EOF
git add -A && git commit -q -m "feat: count a list's pages"
