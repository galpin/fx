## ADDED Requirements

### Requirement: Agent environment

An entry under `agents` MAY hold `env`, an object of string names to string values, in any settings file. Each time factory starts that agent, the process SHALL run with those variables set on top of factory's own environment. Values SHALL be used literally, with no expansion. An agent without `env` SHALL start as before. Across files, `env` SHALL merge per variable name.

#### Scenario: A variable reaches the agent
- **WHEN** `agents.opencode.env` sets `OLLAMA_HOST` to `http://box:11434`
- **THEN** the opencode process starts with `OLLAMA_HOST` set to that value

#### Scenario: Layers merge per variable
- **WHEN** the repository file sets `A` and `B` in an agent's `env` and the user file sets `B`
- **THEN** the effective `env` holds the repository's `A` and the user file's `B`

#### Scenario: A value that is not a string
- **WHEN** an agent's `env` holds a number
- **THEN** every command fails, naming the file
