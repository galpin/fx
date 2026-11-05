## Why

The fx UI tab title is always "fx", so tabs for different projects cannot be told apart.

## What Changes

- The UI sets the browser tab title to "<repo> - fx" once the project's repo name is loaded, using the same `repo` value the project button shows.
- Until the repo name is known the title stays "fx".

## Capabilities

### New Capabilities

### Modified Capabilities

- `ui`: the tab title names the project.

## Impact

- `ui/src/App.tsx`: an effect sets `document.title` from `repo`.
- `ui/src/App.test.tsx`: a test covers the loaded and not-yet-loaded titles.
