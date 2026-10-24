import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));

function check(lines) {
  const dir = mkdtempSync(join(tmpdir(), 'design-check-'));
  mkdirSync(join(dir, 'ui/src'), { recursive: true });
  writeFileSync(join(dir, 'ui/src/probe.tsx'), lines.join('\n'));
  const run = spawnSync('node', [join(here, 'check.mjs'), '--config', join(here, '..', 'check.config.json'), 'ui/src/probe.tsx'], { cwd: dir, encoding: 'utf8' });
  return run.stdout.split('\n').filter((l) => l.startsWith('ui/src/probe.tsx')).map((l) => `${l.split(':')[1]} ${l.split(/\s+/)[2]}`);
}

test('spacing on the grid, the 2px steps and the named exceptions pass', () => {
  assert.deepEqual(check(['<div className="px-5 py-1.5 gap-0.5 pl-[13px] -ml-[11px] p-[3px] inset-x-px left-1/2" />', '.x { padding: 14px 16px; margin-top: 24px; }', "<i style={{ padding: '4px', width: '18px' }} />"]), []);
});

test('spacing off the grid fails, in classes, brackets and CSS', () => {
  assert.deepEqual(check(['<div className="gap-[9px]" />', '<div className="mt-[-7px]" />', '.x { padding: 0 7px; }', '<div className="top-[18px]" />', '<i style={{ paddingLeft: 7 }} />', "<i style={{ marginTop: '7px' }} />"]), ['1 spacing', '2 spacing', '3 spacing', '4 spacing', '5 spacing', '6 spacing']);
});

test('Teal outside the floor, the Running list and the status dots fails', () => {
  assert.deepEqual(check(['<div className="bg-working" />', "const c = 'var(--working)'"]), ['1 working', '2 working']);
});
