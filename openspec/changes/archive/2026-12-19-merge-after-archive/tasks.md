## 1. Accept fx's archive commits after the reviewed one

- [x] 1.1 In `merge()`, accept the review when its commit is the head, or an ancestor of it with only archive commits (one parent, subject `chore(spec): archive …`, files only under `openspec/`) after it
- [x] 1.2 When `gh pr merge` fails after fx pushed an archive commit, say to run `fx:merge` again
- [x] 1.3 Test: GitHub refuses the merge after the archive is pushed; a second `fx merge` merges without a new review
- [x] 1.4 Test: a commit after the review that touches anything outside `openspec/`, or doesn't have the archive subject, is still refused

## 2. Docs and checks

- [x] 2.1 `CHANGELOG.md`: a line under Fixed; check `README.md` for anything this contradicts
- [x] 2.2 Run the tests, shellcheck and `claude plugin validate`
