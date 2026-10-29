# Changelog

Notable changes to `fx`, newest first. The layout follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## Unreleased

### Added

### Changed

- `fx remove` is now `fx close` (#122)

### Fixed

- A merging change shows as working, not under needs you, and a terminal waiting at **Merge?** reads "waiting in a terminal". A merge that was interrupted shows as stopped, and `fx merge N` carries it on. (#134)
- Answering a needs-info issue's questions in the ui now triages it again, so the question form goes once the answers are in (#137)

### Removed
