## ADDED Requirements

### Requirement: pi's question tool and herdr bridge

When `pi` is on PATH, `fx check` SHALL report whether pi has the question tool `rpiv-ask-user-question` and the `pi-herdr-ask-user-bridge` extension, saying `ok` for each that is installed and, for each that is missing, what is lost without it and the `pi install` line that installs it. A package SHALL count as installed when its folder is under `~/.pi/agent/npm/node_modules`, where `pi install npm:` puts it, or is a repository folder `~/.pi/agent/git/<host>/<owner>/<name>` named after it, where `pi install git:` puts it. A missing one SHALL NOT make `fx check` fail.

#### Scenario: Both installed
- **WHEN** `pi` is on PATH, `@juicesharp/rpiv-ask-user-question` is under `~/.pi/agent/npm/node_modules`, and `pi-herdr-ask-user-bridge` was installed from git into `~/.pi/agent/git/github.com/wermarter/pi-herdr-ask-user-bridge`
- **THEN** `fx check` says `ok` for both

#### Scenario: Both missing
- **WHEN** `pi` is on PATH and neither package is installed, and every skill and tool fx needs is there
- **THEN** `fx check` warns that pi asks its questions in chat without the question tool and that, in herdr, a pi agent waiting on a question doesn't show as blocked without the bridge, gives each one's `pi install` line, and passes

#### Scenario: pi not on PATH
- **WHEN** `pi` is not on PATH
- **THEN** `fx check` says nothing about pi's question tool or bridge
