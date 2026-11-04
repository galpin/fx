## Context

The Issues section is the scroll container (`overflow-auto`, `container-type: size`). Inside it a row holds `<Issues>` (backlog nav and article) and the Running aside. The backlog nav is pinned with `@min-[740px]:sticky top-0 h-[100cqh] self-start`. The aside has none of that and the row stretches it to the detail's height, so it scrolls with the detail.

## Decisions

- Give the aside the same pinning: `sticky top-0 h-[100cqh] self-start overflow-auto`, applied only at the width where it sits beside `<Issues>`. That is the 740px basis of `<Issues>` plus the aside's 280px basis, 1020px. Below it the aside wraps under the detail, where pinning would be wrong, so it keeps its current layout.
- `overflow-auto` so a long queue scrolls inside the pinned aside instead of being clipped.
- A comment beside the breakpoint notes that 1020px is 740px plus 280px, matching the existing note in `Issues.tsx`.
