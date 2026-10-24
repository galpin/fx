#!/usr/bin/env node
// Design-language check for fx ui. No dependencies; Node 18+.
// Usage: check.mjs [--changed | --all | file ...] [--config path]
// Suppress a deliberate exception by putting "design-ok" (with a reason) in a comment on that line.
import { readFileSync, existsSync, statSync, readdirSync } from 'node:fs';
import { execSync } from 'node:child_process';
import { join, dirname, relative, extname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const cfgPath = args.includes('--config') ? args[args.indexOf('--config') + 1] : join(here, '..', 'check.config.json');
const cfg = JSON.parse(readFileSync(cfgPath, 'utf8'));
const cwd = process.cwd();

const globToRe = (g) => new RegExp('^' + g.split('**').map((p) => p.split('*').map((s) => s.replace(/[.+^${}()|[\]\\?]/g, '\\$&')).join('[^/]*')).join('.*') + '$');
const ignores = (cfg.ignore || []).map(globToRe);
const tokenFiles = new Set((cfg.tokenFiles || []).map((f) => relative(cwd, resolve(cwd, f))));
const exts = new Set(cfg.extensions || ['.ts', '.tsx', '.js', '.jsx', '.css']);
const inRoots = (f) => (cfg.roots || ['.']).some((r) => f === r || f.startsWith(r.replace(/\/$/, '') + '/'));
const wanted = (f) => exts.has(extname(f)) && inRoots(f) && !ignores.some((re) => re.test(f)) && existsSync(f) && statSync(f).isFile();

function walk(dir, out = []) {
  if (!existsSync(dir)) return out;
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, e.name);
    if (e.isDirectory()) { if (e.name !== 'node_modules' && e.name !== 'dist') walk(p, out); } else out.push(relative(cwd, p));
  }
  return out;
}
function changedFiles() {
  const run = (c) => { try { return execSync(c, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).split('\n').filter(Boolean); } catch { return []; } };
  return [...new Set([...run('git diff --name-only HEAD'), ...run('git diff --name-only --cached'), ...run('git ls-files --others --exclude-standard')])];
}

let files;
if (args.includes('--all')) files = (cfg.roots || ['.']).flatMap((r) => walk(r));
else if (args.includes('--changed')) files = changedFiles();
else files = args.filter((a, i) => !a.startsWith('--') && args[i - 1] !== '--config');
files = files.map((f) => relative(cwd, resolve(cwd, f))).filter(wanted);

if (!files.length) { console.log('design-language: nothing to check'); process.exit(0); }

const sizes = new Set(cfg.fontSizes), radii = new Set(cfg.radii), durs = new Set(cfg.durationsMs);
const spaceExceptions = new Set(cfg.spacingExceptionsPx || []);
const onGrid = (px) => px === 0 || spaceExceptions.has(px) || (px <= 16 ? px % 2 === 0 : px % 4 === 0);
const workingFiles = new Set((cfg.workingFiles || []).map((f) => relative(cwd, resolve(cwd, f))));
const fonts = (cfg.fonts || []).map((f) => f.toLowerCase());
const twText = { xs: 12, sm: 14, base: 16, lg: 18, xl: 20, '2xl': 24, '3xl': 30, '4xl': 36, '5xl': 48 };
const palette = 'slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose|black|white';
const twPaletteRe = new RegExp(`\\b(?:bg|text|border|ring|fill|stroke|from|to|via|outline|decoration|divide|placeholder|caret|accent)-(?:${palette})(?:-\\d{2,3})?(?:\\/\\d+)?\\b`, 'g');

const findings = [];
const add = (f, n, col, level, rule, msg) => findings.push({ f, n, col, level, rule, msg });

function strings(line) {
  const out = [];
  const re = /(['"`])((?:\\.|(?!\1).)*)\1|>([^<>{}]+)</g;
  let m;
  while ((m = re.exec(line))) {
    const text = m[2] ?? m[3];
    if (text && /[A-Za-z]/.test(text) && !/^[\w.\-/@:]+$/.test(text.trim())) out.push({ text, idx: m.index });
  }
  return out;
}

for (const f of files) {
  const isToken = tokenFiles.has(f);
  const lines = readFileSync(f, 'utf8').split('\n');
  lines.forEach((line, i) => {
    const n = i + 1;
    if (/design-ok/.test(line)) return;
    const code = line.replace(/\/\/.*$/, '');
    let m;
    if (!isToken) {
      for (const re of [/#[0-9a-fA-F]{3}(?:[0-9a-fA-F]{3})?(?:[0-9a-fA-F]{2})?\b/g, /\b(?:rgba?|hsla?|oklch|oklab|lab|lch)\(/g]) {
        while ((m = re.exec(code))) {
          const prev = code[m.index - 1] || ' ';
          if (/^#\d+$/.test(m[0]) && !/[:'"`(\[,]/.test(prev)) continue; // issue numbers like #418
          add(f, n, m.index + 1, 'error', 'raw-colour', `"${m[0]}" — use a token from the tokens file`);
        }
      }
      if ((m = /cubic-bezier\(/.exec(code))) add(f, n, m.index + 1, 'error', 'raw-easing', 'use var(--ease-ui) or var(--ease-spatial)');
      if (/box-shadow\s*:\s*(?!\s|none|var\()/.test(code) || /boxShadow\s*:\s*['"`](?!none|var\()/.test(code)) add(f, n, 1, 'warn', 'raw-shadow', 'use var(--shadow-sm) or var(--shadow-lg)');
    }
    while ((m = twPaletteRe.exec(code))) add(f, n, m.index + 1, 'error', 'tailwind-palette', `"${m[0]}" — use token utilities (bg-card, text-muted-foreground, …)`);
    const fsRe = /text-\[(\d+(?:\.\d+)?)px\]|font-size\s*:\s*(\d+(?:\.\d+)?)px|fontSize\s*:\s*['"]?(\d+(?:\.\d+)?)(?:px)?\b/g;
    while ((m = fsRe.exec(code))) { const v = +(m[1] || m[2] || m[3]); if (!sizes.has(v)) add(f, n, m.index + 1, 'error', 'font-size', `${v}px is not on the type scale (${[...sizes].join(', ')})`); }
    const twTextRe = /\btext-(xs|sm|base|lg|xl|[2-5]xl)\b/g;
    while ((m = twTextRe.exec(code))) { const v = twText[m[1]]; if (!sizes.has(v)) add(f, n, m.index + 1, 'error', 'font-size', `text-${m[1]} (${v}px) is not on the type scale`); }
    const rRe = /rounded(?:-[trblse]{1,2})?-\[(\d+)px\]|border-radius\s*:\s*(\d+)px|borderRadius\s*:\s*['"]?(\d+)/g;
    while ((m = rRe.exec(code))) { const v = +(m[1] || m[2] || m[3]); if (!radii.has(v)) add(f, n, m.index + 1, 'error', 'radius', `${v}px radius — use 6, 8 or 12 (or full)`); }
    if ((m = /\brounded(?:-[trblse]{1,2})?-(xl|2xl|3xl)\b/.exec(code))) add(f, n, m.index + 1, 'warn', 'radius', `rounded-${m[1]} — use rounded-sm/md/lg mapped to 6/8/12`);
    const spRe = /(?<![\w-])-?(?:p[xytblrse]?|m[xytblrse]?|gap(?:-[xy])?|space-[xy]|inset(?:-[xy])?|top|left|right|bottom)-(?:\[-?(\d+(?:\.\d+)?)px\]|(\d+(?:\.\d+)?))(?![\w.\]])/g;
    while ((m = spRe.exec(code))) { const v = m[1] ? +m[1] : +m[2] * 4; if (!onGrid(v)) add(f, n, m.index + 1, 'error', 'spacing', `${v}px — spacing is on the 4px grid, with 2px steps up to 16px`); }
    const cssSpRe = /(?<![\w-])(?:padding|margin|gap|row-gap|column-gap|rowGap|columnGap)(?:-[a-z]+|[A-Z][a-z]+)?\s*:\s*(?:['"]([^'"]*)['"]|([^;},'"]+))/g;
    while ((m = cssSpRe.exec(code))) {
      const value = m[1] ?? m[2];
      const values = /^\s*\d+(?:\.\d+)?\s*$/.test(value) ? [value.trim()] : [...value.matchAll(/(\d+(?:\.\d+)?)px/g)].map((px) => px[1]);
      for (const v of values) if (!onGrid(+v)) add(f, n, m.index + 1, 'error', 'spacing', `${v}px — spacing is on the 4px grid, with 2px steps up to 16px`);
    }
    if (!workingFiles.has(f) && (m = /\b(?:bg|text|border|fill|stroke|ring|outline|from|to|via)-working\b|--working\b/.exec(code))) add(f, n, m.index + 1, 'error', 'working', 'Teal means an agent is working on the change; use dot() from lib/runs.ts or the .sweep class');
    const dRe = /\bduration-(\d+)\b|duration-\[(\d+)ms\]|(?:transition|animation)[^;'"`]*?\b(\d*\.?\d+)(ms|s)\b/g;
    while ((m = dRe.exec(code))) {
      if (/var\(--dur-/.test(m[0])) continue;
      const v = m[1] ? +m[1] : m[2] ? +m[2] : m[4] === 's' ? Math.round(+m[3] * 1000) : +m[3];
      if (!durs.has(v)) add(f, n, m.index + 1, 'error', 'duration', `${v}ms — use 120/240/360/480ms (var(--dur-*))`);
    }
    if ((m = /\banimate-(spin|ping|pulse|bounce)\b|\binfinite\b/.exec(code))) add(f, n, m.index + 1, 'warn', 'looping-motion', 'only the needs-you pulse and the Teal work-in-progress sweep may loop; justify with design-ok or remove');
    if ((m = /from\s+['"](react-icons|@heroicons|@radix-ui\/react-icons|@tabler\/icons|phosphor-react|@phosphor-icons)[^'"]*['"]/.exec(code))) add(f, n, m.index + 1, 'error', 'icons', `${m[1]} — use lucide-react`);
    if ((m = /strokeWidth=\{?['"]?(\d+(?:\.\d+)?)/.exec(code)) && +m[1] !== 2) add(f, n, m.index + 1, 'warn', 'icons', `strokeWidth ${m[1]} — icons use 2`);
    const famRe = /font-family\s*:\s*([^;]+)|fontFamily\s*:\s*['"`]([^'"`]+)/g;
    while ((m = famRe.exec(code))) {
      const v = (m[1] || m[2]).toLowerCase();
      if (/var\(--font-/.test(v) || isToken) continue;
      const first = v.split(',')[0].replace(/['"]/g, '').trim();
      if (!fonts.includes(first) && !/^(inherit|ui-monospace|ui-sans-serif|system-ui|monospace|sans-serif)$/.test(first)) add(f, n, m.index + 1, 'error', 'font', `"${first}" — use Instrument Sans or JetBrains Mono`);
    }
    if ((m = /\btext-signal\b|(?<!-)color\s*:\s*var\(--signal\)/.exec(code))) add(f, n, m.index + 1, 'error', 'signal-text', 'signal is never a text colour (dots, rings, borders only)');
    if (!isToken && (m = /(?<![-\w])shadow-(md|lg|xl|2xl|inner)\b/.exec(code))) add(f, n, m.index + 1, 'warn', 'raw-shadow', `shadow-${m[1]} — use the shadow-sm / shadow-lg tokens`);
    for (const s of strings(line)) {
      for (const b of cfg.bannedTerms || []) {
        const re = new RegExp(`\\b${b.term.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\b`, b.caseSensitive ? '' : 'i');
        if (re.test(s.text)) add(f, n, s.idx + 1, 'error', 'glossary', `"${b.term}" in UI text — use "${b.use}"`);
      }
    }
  });
}

const errors = findings.filter((x) => x.level === 'error').length;
for (const x of findings) console.log(`${x.f}:${x.n}:${x.col}  ${x.level.padEnd(5)}  ${x.rule.padEnd(15)} ${x.msg}`);
console.log(`\ndesign-language: ${files.length} file(s), ${errors} error(s), ${findings.length - errors} warning(s)`);
process.exit(errors ? 1 : 0);
