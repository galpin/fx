## 1. Spec tab layout

- [x] 1.1 In `ui/src/components/Spec.tsx`, wrap the tab in `@container flex min-h-0 flex-1 flex-col` with an inner `flex min-h-0 flex-1 flex-col @xl:flex-row`, and give the nav and body `min-h-0 overflow-auto` with the nav's narrow-width border and `@xl:max-w-[260px] @xl:border-r` as in `Changes.tsx`
- [x] 1.2 Check in the Ladle gallery (`ui/src/stories/Panels.stories.tsx`) and `npm test` in `ui` that a long document scrolls beside the list, at wide and narrow widths
