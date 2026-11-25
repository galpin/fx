default:
    @just --list

# Debug build of fx and the test fakes
build:
    cargo build --all-targets

# Optimised build of fx
release:
    cargo build --release

# Install the page's dependencies
ui-install:
    npm ci --prefix ui

# Build the page into ui/dist, which fx embeds; cargo build also does this
ui:
    npm run build --prefix ui

# Ladle gallery of the tokens, controls and views, in light and dark
ui-gallery:
    npm run gallery --prefix ui

# The page's unit tests
ui-test:
    npm test --prefix ui

# Vite with hot reload, proxying /api to `fx ui --no-open --port 7777`; open Vite's address with the token fx printed
ui-dev:
    npm run dev --prefix ui

# Install fx onto your PATH
install:
    cargo install --path . --locked

test:
    cargo test

lint:
    cargo clippy --all-targets -- -D warnings

fmt:
    cargo fmt

# Everything CI would run: format, lint, tests, the page and its design check, and the OpenSpec changes
check: ui-test
    npm run typecheck --prefix ui
    just design-check --all
    node --test .claude/skills/design-language/scripts/check.test.mjs
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    openspec validate --all --strict

# Run real agents end to end on the cases under evals/ and log the results; costs real money
eval *cases:
    cargo build --quiet --examples --bin fx
    cargo run --quiet --example eval -- {{cases}}

# Run fx from source, such as `just fx issues`
fx *args:
    cargo run --quiet -- {{args}}

# Check changed front-end files against the design language (docs/design); `--all` for everything
design-check *args="--changed":
    node .claude/skills/design-language/scripts/check.mjs {{args}}

# fx-skills, the package that puts the agent skills in a repository
skills-test:
    cd python && PYTHONPATH=src python3 -m unittest discover -s tests
