## 1. Page

- [x] 1.1 `ui/src/App.tsx`: derive `holding = runs.some((r) => r.driven && r.stop !== null)` and make the reload interval 3 000 ms while it is true, 60 000 ms otherwise; the effect depends on it, so the timer is cleared and recreated when it flips; keep the focus listener.
- [x] 1.2 `ui/src/App.test.tsx`: with fake timers, a run that is `driven` with a `stop` is refetched after 3 seconds and again after 3 more; once the served run is no longer driven, the next refetch returns to the 60 second pace.
