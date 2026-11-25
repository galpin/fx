"""Puts fx's skills in a repository and creates the GitHub labels they use."""

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

SKILLS = ("fx", "create-verification-skill")

# The same stages, in the same order, as STAGES in the fx skill's scripts/fx.sh.
STAGES = {
    "needs info": "d93f0b",
    "parent": "5319e7",
    "ready": "0e8a16",
    "queued": "c5def5",
    "proposing": "bfd4f2",
    "proposed": "fef2c0",
    "building": "1d76db",
    "ready to merge": "0e8a16",
    "failed": "b60205",
    "merged": "6f42c1",
}
NEEDS_YOU = ("fx: needs you", "e99695")
KINDS = ("bug", "enhancement", "performance", "documentation", "chore", "question")


class Refused(Exception):
    pass


def bundled() -> Path:
    return Path(__file__).parent / "skills"


def run(args, cwd: Path) -> str:
    try:
        done = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    except FileNotFoundError:
        raise Refused(f"`{args[0]}` is not installed or not on PATH")
    if done.returncode != 0:
        raise Refused(f"`{' '.join(args)}` failed: {(done.stderr or done.stdout).strip()}")
    return done.stdout


def repo_root(cwd: Path) -> Path:
    try:
        return Path(run(["git", "rev-parse", "--show-toplevel"], cwd).strip())
    except Refused:
        raise Refused("run this inside a git repository")


def files(tree: Path) -> dict:
    return {p.relative_to(tree).as_posix(): p.read_bytes() for p in tree.rglob("*") if p.is_file()}


def install(root: Path, source: Path) -> list:
    """Copies each of fx's skills into .agents/skills, replacing an older copy and nothing else."""
    done = []
    for name in SKILLS:
        src, dest = source / name, root / ".agents" / "skills" / name
        if not dest.exists():
            status = "added"
        elif files(dest) == files(src):
            done.append((name, "unchanged"))
            continue
        else:
            status = "updated"
            shutil.rmtree(dest)
        shutil.copytree(src, dest)
        done.append((name, status))
    return done


def junction(link: Path, target: Path) -> None:
    # A junction needs no admin rights or Developer Mode, unlike a symlink on Windows.
    subprocess.run(["cmd", "/c", "mklink", "/J", str(link), str(target)], check=True, capture_output=True)


def link(root: Path) -> list:
    """Links each skill in .agents/skills into .claude/skills, where Claude Code looks.

    A link in git would check out as a plain file on Windows, so links are made on each machine and
    kept out of git."""
    agents, claude = root / ".agents" / "skills", root / ".claude" / "skills"
    done, ignored = [], []
    for skill in sorted(p for p in agents.iterdir() if (p / "SKILL.md").is_file()) if agents.is_dir() else []:
        target = claude / skill.name
        ignored.append(f"/.claude/skills/{skill.name}")
        if os.path.realpath(target) == os.path.realpath(skill):
            done.append((skill.name, "linked already"))
            continue
        if os.path.lexists(target):
            done.append((skill.name, f"left alone: {target} is not a link to it"))
            ignored.pop()
            continue
        claude.mkdir(parents=True, exist_ok=True)
        if os.name == "nt":
            junction(target, skill)
        else:
            os.symlink(os.path.relpath(skill, claude), target, target_is_directory=True)
        done.append((skill.name, "linked"))
    ignore(root / ".gitignore", ignored)
    return done


def ignore(path: Path, entries: list) -> None:
    text = path.read_text() if path.exists() else ""
    have = set(text.splitlines())
    missing = [e for e in entries if e not in have]
    if missing:
        sep = "" if not text or text.endswith("\n") else "\n"
        path.write_text(text + sep + "".join(f"{e}\n" for e in missing))


def wanted_labels() -> list:
    stages = [(f"fx: {name}", colour) for name, colour in STAGES.items()]
    return stages + [NEEDS_YOU] + [(kind, "ededed") for kind in KINDS]


def labels(root: Path) -> list:
    """Creates the labels fx uses that the GitHub repository lacks, matching names in any case."""
    have = {line.strip().lower() for line in run(["gh", "label", "list", "--limit", "1000", "--json", "name", "--jq", ".[].name"], root).splitlines()}
    created = []
    for name, colour in wanted_labels():
        if name.lower() not in have:
            run(["gh", "label", "create", name, "--color", colour], root)
            created.append(name)
    return created


def check_github(root: Path) -> None:
    try:
        run(["gh", "auth", "status"], root)
    except Refused as e:
        raise Refused(f"gh is not signed in; run `gh auth login`\n{e}")
    try:
        run(["gh", "repo", "view", "--json", "name"], root)
    except Refused:
        raise Refused("this repository's origin is not on GitHub, or gh can't see it; fx needs one there")


def init(root: Path) -> None:
    check_github(root)
    for name, status in install(root, bundled()):
        print(f"{name}: {status}")
    for name, status in link(root):
        print(f"{name} for Claude Code: {status}")
    created = labels(root)
    print(f"labels: created {', '.join(created)}" if created else "labels: all there")
    print("\nCommit .agents/skills and .gitignore when you're ready.")
    if not (root / ".agents" / "skills" / "verify" / "SKILL.md").is_file():
        print(
            "Next, ask your agent to create the verification skill, which lets agents drive your app"
            " to prove a change works: /create-verification-skill in Claude Code,"
            " $create-verification-skill in Codex, @create-verification-skill in OpenCode."
        )


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(prog="fx-skills", description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("init", help="add or update fx's skills here, link them for Claude Code and create fx's labels")
    sub.add_parser("link", help="link every skill in .agents/skills into .claude/skills for Claude Code")
    args = parser.parse_args(argv)
    try:
        root = repo_root(Path.cwd())
        if args.command == "init":
            init(root)
        else:
            for name, status in link(root):
                print(f"{name}: {status}")
    except Refused as e:
        print(f"fx-skills: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
