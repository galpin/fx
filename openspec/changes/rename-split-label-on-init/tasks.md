## 1. Rename the label

- [ ] 1.1 In `src/init.rs`, add `("fx: split", "fx: parent")` to `RENAMED_LABELS` and make its length 2
- [ ] 1.2 Extend `renames_the_old_label_instead_of_creating_the_new_one`: drop `fx: parent` from `others` too, and cover split only, split with parent, and neither (two labels to create, no rename)
- [ ] 1.3 Run the checks and `openspec validate rename-split-label-on-init --strict`
