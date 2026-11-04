## 1. Page

- [ ] 1.1 `ui/src/App.tsx`: on the "Running and queue" aside, add `@min-[1020px]:sticky @min-[1020px]:top-0 @min-[1020px]:h-[100cqh] @min-[1020px]:self-start @min-[1020px]:overflow-auto`, with a one-line note that 1020px is the issue's 740px plus the aside's 280px basis.
- [ ] 1.2 Check in the browser at 1280px with a long issue: the detail scrolls and both sidebars stay; a long queue scrolls inside the aside. At 900px the aside is under the detail and scrolls with it.

## 2. Checks

- [ ] 2.1 `just ui`, commit `ui/dist`; `openspec validate fix-ui-issues-running-sidebar-fixed --strict` passes.
