import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path

from fx_skills import cli

SOURCE = Path(__file__).resolve().parents[2] / ".agents" / "skills"


def git_repo(dir: Path) -> Path:
    subprocess.run(["git", "init", "-q", str(dir)], check=True)
    return dir


class Install(unittest.TestCase):
    def test_adds_then_leaves_alone_then_replaces_only_its_own_skills(self):
        with tempfile.TemporaryDirectory() as d:
            root = git_repo(Path(d))
            mine = root / ".agents" / "skills" / "mine"
            mine.mkdir(parents=True)
            (mine / "SKILL.md").write_text("mine")

            self.assertEqual(cli.install(root, SOURCE), [("fx", "added")])
            self.assertEqual(cli.install(root, SOURCE)[0], ("fx", "unchanged"))

            stale = root / ".agents" / "skills" / "fx" / "stale.md"
            stale.write_text("old")
            self.assertEqual(cli.install(root, SOURCE)[0], ("fx", "updated"))
            self.assertFalse(stale.exists())
            self.assertEqual((mine / "SKILL.md").read_text(), "mine")


class Link(unittest.TestCase):
    def test_links_each_skill_once_ignores_the_links_and_leaves_real_folders(self):
        with tempfile.TemporaryDirectory() as d:
            root = git_repo(Path(d))
            cli.install(root, SOURCE)
            taken = root / ".agents" / "skills" / "taken"
            taken.mkdir()
            (taken / "SKILL.md").write_text("taken")
            claude = root / ".claude" / "skills"
            (claude / "taken").mkdir(parents=True)
            (root / ".gitignore").write_text("/target")

            done = dict(cli.link(root))
            self.assertEqual(done["fx"], "linked")
            self.assertTrue(done["taken"].startswith("left alone"))
            self.assertEqual(os.readlink(claude / "fx"), "../../.agents/skills/fx")
            self.assertTrue((claude / "fx" / "SKILL.md").is_file())

            self.assertEqual(dict(cli.link(root))["fx"], "linked already")
            self.assertEqual((root / ".gitignore").read_text(), "/target\n/.claude/skills/fx\n")


class Labels(unittest.TestCase):
    def test_creates_only_the_labels_missing_in_any_case(self):
        with tempfile.TemporaryDirectory() as d:
            root = git_repo(Path(d))
            bin, log = Path(d) / "bin", Path(d) / "gh.log"
            bin.mkdir()
            gh = bin / "gh"
            gh.write_text(
                "#!/bin/sh\n"
                f'echo "$*" >> {log}\n'
                'if [ "$1 $2" = "label list" ]; then printf "BUG\\nfx: Ready\\nother\\n"; fi\n'
            )
            gh.chmod(0o755)
            path = os.environ["PATH"]
            os.environ["PATH"] = f"{bin}{os.pathsep}{path}"
            try:
                created = cli.labels(root)
            finally:
                os.environ["PATH"] = path

            self.assertNotIn("bug", created)
            self.assertNotIn("fx: ready", created)
            self.assertIn("fx: needs you", created)
            self.assertEqual(len(created), len(cli.wanted_labels()) - 2)
            self.assertIn("label create fx: ready to merge --color 0e8a16", log.read_text())


class Stages(unittest.TestCase):
    def test_match_the_fx_skill_script(self):
        script = (SOURCE / "fx" / "scripts" / "fx.sh").read_text()
        line = re.search(r"^STAGES=\((.*)\)$", script, re.M).group(1)
        stages = [a or b for a, b in re.findall(r'"([^"]+)"|(\S+)', line)]
        self.assertEqual(stages, list(cli.STAGES))
        kinds = re.search(r"^KINDS=\((.*)\)$", script, re.M).group(1).split()
        self.assertEqual(kinds, list(cli.KINDS))


if __name__ == "__main__":
    unittest.main()
