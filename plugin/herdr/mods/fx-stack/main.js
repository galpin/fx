import { View, div, svg } from "gpui-kit";
import { h_flex, v_flex } from "gpui-base";
import { layout, window, settings, agents, nextCommand, focused, panes, props, run, spaces, terminals, theme, shared, setShared, appHome, readTextFile, writeTextFile, checking, exec, home } from "herdr";

function shownSpace() {
  const f = focused();
  return f ? spaces().find(s => s.id === f.space) : null;
}

const isPlain = (space) => Boolean(space && (shared("fxPlain") ?? {})[space.id]);

const isReview = (labels) => labels?.["fx.role"] === "review";

// The space's first tab is its mission control. The stack holds every fx agent's tab, plus the
// reviewers of its change agents, which fx starts as helpers without a tab. Other tabs stay tabs.
function tabTerminals(space) {
  const all = panes();
  const labels = Object.fromEntries(terminals().filter(t => t.state === "live").map(t => [t.address, t.labels ?? {}]));
  return space.tabs.slice(1).map(tab => {
    const p = all.find(p => p.tab === tab.id && p.terminal);
    return { tab, address: p?.terminal, labels: labels[p?.terminal] ?? {} };
  });
}

const isFx = (labels) => Boolean(labels["fx.issue"]);

function scratchTabs(space) {
  return space ? tabTerminals(space).filter(i => !isFx(i.labels)).map(i => i.tab) : [];
}

function others(space) {
  if (!space) return [];
  const items = tabTerminals(space).filter(i => i.address && isFx(i.labels))
    .map(({ address, labels }) => ({ address, labels }));
  const seen = new Set(items.map(i => i.address));
  const changes = items.filter(i => i.labels["fx.role"] === "change");
  for (const t of terminals().filter(t => t.state === "live")) {
    const l = t.labels ?? {};
    if (!isReview(l) || seen.has(t.address)) continue;
    if (changes.some(c => c.labels["fx.repo"] === l["fx.repo"] && c.labels["fx.issue"] === l["fx.issue"])) {
      items.push({ address: t.address, labels: l });
    }
  }
  return items.sort((a, b) => order(a) - order(b));
}

// Issues in number order, each change agent above its reviewer.
const order = ({ labels }) => Number(labels["fx.issue"]) * 2 + (isReview(labels) ? 1 : 0);

// Catppuccin from the theme: red means blocked and mauve (accent) means done, so issues get the rest.
const ISSUE = ["ansi2", "ansi3", "ansi4", "ansi5", "ansi6"];
const issueColor = (labels) => {
  const n = Number(labels?.["fx.issue"]);
  return Number.isFinite(n) ? ISSUE[n % ISSUE.length] : null;
};

// The sidebar (sheet-side) keeps each space's color, a theme color name or a hex, defaulting to cyan.
const spaceColor = (t, space) => {
  const c = (shared("space.colors") ?? {})[space.id] ?? "ansi6";
  return /^#[0-9a-f]{6}$/i.test(c) ? c : t[c] ?? t.foreground;
};

function stateOf(address) {
  const term = terminals().find(x => x.address === address);
  const pane = panes().find(x => x.terminal === address);
  const agent = agents().find(x => x.address === address);
  const status = agent?.status ?? pane?.status ?? (typeof term?.status === "string" ? term.status : null);
  return { term, pane, agent, status, labels: term?.labels ?? {} };
}

// A reviewer's title only restates the issue; its change agent's title names it.
function titleOf({ term, pane, labels }, address) {
  const issue = labels["fx.issue"];
  const change = issue && terminals().find(x => x.labels?.["fx.repo"] === labels["fx.repo"]
    && x.labels?.["fx.issue"] === issue && x.labels?.["fx.role"] === "change" && x.state === "live");
  return (change?.title || pane?.title || term?.title || address).replace(/^[\u2800-\u28ff\u25cb\u25cf\u2022\u2733]\s*/, "").replace(/\s*\|\s*\d+$/, "").replace(/\s*#\d+$/, "");
}

const reviewerOf = (list, labels) => list.find(i => isReview(i.labels)
  && i.labels["fx.repo"] === labels["fx.repo"] && i.labels["fx.issue"] === labels["fx.issue"]);

// fx-focus: the list's selection, else the first agent that needs you, else the first.
function selected(list) {
  const agents = list.filter(i => !isReview(i.labels));
  return agents.find(i => i.address === shared("fxSel"))
    ?? agents.find(i => stateOf(i.address).status === "blocked") ?? agents[0] ?? null;
}

// fx-focus's board, from what herdr sees: the issue's stage on GitHub would need polling gh.
const LANES = [["blocked", "Needs you"], ["building", "Building"], ["reviewing", "Reviewing"], ["waiting", "Waiting"]];
// Lane colours stay clear of red (needs you), which only the first lane uses.
const LANE_INK = { blocked: "ansi1", building: "ansi3", reviewing: "ansi4", waiting: "dim" };
const STAGES = ["needs info", "parent", "ready", "queued", "proposing", "proposed", "building", "ready to merge", "failed", "merged"];
const stageRank = (stage) => stage === "" ? Infinity : (STAGES.indexOf(stage) + 1 || STAGES.length + 1);
const CARD_H = 48, LANE_HEAD = 30, LINE = 26, LINE_HEAD = 22, TITLE = 26, ISSUES_MAX = 240;

const cardTitle = (t, name, n) => h_flex().h(TITLE).flex_none().px(12).gap(6).items_center()
  .text_size(12).font_semibold().text_color(t.foreground).child(div().child(name)).child(div().text_color(t.dim).child(`${n}`));

function lanesOf(list) {
  const lanes = Object.fromEntries(LANES.map(([k]) => [k, []]));
  for (const i of list.filter(i => !isReview(i.labels))) {
    const s = stateOf(i.address).status, rev = reviewerOf(list, i.labels), r = rev && stateOf(rev.address).status;
    const lane = s === "blocked" || r === "blocked" ? "blocked" : s === "working" ? "building" : r === "working" ? "reviewing" : "waiting";
    lanes[lane].push({ ...i, rev });
  }
  return lanes;
}

const rgb = (hex) => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
const lum = (hex) => {
  const [r, g, b] = rgb(hex).map(v => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const contrast = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((m, n) => n - m); return (x + 0.05) / (y + 0.05); };
const mix = (a, b, k) => "#" + rgb(a).map((v, i) => Math.round(v + (rgb(b)[i] - v) * k).toString(16).padStart(2, "0")).join("");

// Latte's surface is too dark under small text, so a light theme's agent list sits on the base colour.
const isLight = (t) => /^#[0-9a-f]{6}/i.test(t.background ?? "") && lum(t.background.slice(0, 7)) > 0.5;
const panelKey = (t) => isLight(t) ? "background" : "surface";

// Text colours this mod draws, pushed toward the foreground until they read at 4.5:1 on every
// surface they sit on: Latte's dim, yellow, green and blue don't.
const INKS = ["dim", "muted", "accent", "working", "ansi1", "ansi2", "ansi3", "ansi4", "ansi5", "ansi6"];
function legible(t) {
  const grounds = [t.background, t.chrome, t[panelKey(t)]].filter(c => /^#[0-9a-f]{6}/i.test(c ?? "")).map(c => c.slice(0, 7));
  const out = { ...t };
  for (const k of INKS) {
    if (!/^#[0-9a-f]{6}/i.test(t[k] ?? "")) continue;
    let c = t[k].slice(0, 7);
    for (let i = 1; i <= 20 && grounds.some(g => contrast(c, g) < 4.5); i++) c = mix(t[k].slice(0, 7), t.foreground.slice(0, 7), i / 20);
    out[k] = c;
  }
  return out;
}

function ago(since) {
  if (!since) return "";
  const s = Math.max(0, Math.round((Date.now() - since) / 1000));
  return s < 60 ? `${s}s` : s < 3600 ? `${Math.floor(s / 60)}m` : `${Math.floor(s / 3600)}h`;
}

function find(node, id) {
  if (node?.id === id) return node;
  for (const c of node?.children ?? []) {
    const hit = find(c, id);
    if (hit) return hit;
  }
  return null;
}

// Agents are rounded cards on the darker desk, so they read as secondary to the full-bleed mission control.
const CARD = { background: "background", corners: { radii: [11, 11, 11, 11], outside: "chrome" } };

function entry({ address, labels }, open, zoom) {
  const folded = isReview(labels) && !open.includes(address) && zoom !== address;
  const head = { id: `fx-h-${address}`, type: "block", content: { mod: "fx-stack", props: { terminal: address } }, size: { px: 30 } };
  const node = folded
    ? { ...CARD, id: `fx-a-${address}`, type: "column", size: { px: 30 }, children: [head] }
    : { ...CARD, id: `fx-a-${address}`, type: "column", min: 120, children: [head, { id: `fx-t-${address}`, type: "block", content: { terminal: address } }] };
  if (zoom && zoom !== address) node.hidden = true;
  return node;
}

function focusOf(list) {
  const sel = selected(list);
  const rev = sel && reviewerOf(list, sel.labels);
  return { sel, rev, shown: sel ? (shared("fxView") === "review" && rev ? rev.address : sel.address) : null };
}

const p_title = () => props()?.title ?? "Mission Control";
const zoomed = () => shared("fxZoom") ?? null;
const money = (v) => `$${(v ?? 0).toFixed(2)}`;
const sum = (xs, k) => xs.reduce((s, x) => s + (x[k] ?? 0), 0);
const costsUpdated = (folder) => { const c = shared("fxCost"); return c?.folder === folder ? c.data?.updated_at : undefined; };
// fx keeps a repository's cost files in $FX_HOME/<owner>__<repo>, named from its origin as fx's repo_name does.
// fx herdr install writes FX_HOME into the title block's props, since a mod can't read fx's environment.
// A space's folder can be stale; its first tab's terminal is where its repository is now.
const repoFolder = (space) => panes().find(p => p.tab === space.tabs[0]?.id && p.terminal)?.cwd ?? space.folder;
async function costDir(space) {
  const r = await exec("git", ["remote", "get-url", "origin"], { cwd: repoFolder(space), on: space.machine });
  if (r.code !== 0 || !r.stdout.trim()) return null;
  const [owner, name] = r.stdout.trim().replace(/\/$/, "").replace(/\.git$/, "").split(/[/:]/).slice(-2);
  return `${props()?.fx_home ?? `${home()}/.fx`}/${owner}__${name}`;
}
const choose = (address) => { setShared("fxSel", address); setShared("fxView", "agent"); };
const opened = () => shared("fxOpen") ?? [];

export default class Stack extends View {
  init(_props, cx) {
    this.applied = null;
    const p = props();
    // Time in status is shown to the minute after the first one; redraw only that often.
    if (p?.terminal) cx.timer.every(15000, (cx) => cx.notify());
    // The title bar is always shown, so it loads the costs; the card above the agents only reads them.
    if (p?.title && !checking()) {
      this.ticks = 0;
      cx.timer.every(30000, (cx) => { if (window()?.visible) this.refreshCost(cx, ++this.ticks % 2 === 0); });
      return;
    }
    if (!p?.sync || checking()) return;
    // The issues card can start hidden, and hidden mods never start, so this always-shown copy fetches its list.
    cx.timer.every(60000, (cx) => this.refreshIssues(cx));
    // cmd-shift-enter in this layout: pane.zoom can't reach layout terminal blocks.
    cx.spawn(async (cx) => {
      for (;;) {
        const c = await nextCommand();
        if (c === "tabnext" || c === "tabprev") {
          const space = shownSpace();
          if (!space) continue;
          if (isPlain(space)) { run(c === "tabnext" ? "tab.next" : "tab.prev", {}); continue; }
          const first = space.tabs[0], active = space.tabs.find(x => x.active), f = focused();
          const mc = panes().find(x => x.tab === first?.id && x.terminal)?.pane;
          const stops = [{ pane: mc }, ...others(space).filter(i => !isReview(i.labels)).map(i => ({ agent: i.address })),
            ...scratchTabs(space).map(tab => ({ tab }))];
          const isAt = (stop) => stop.tab ? stop.tab.id === active?.id
            : active === first && (stop.agent ? !f?.pane && f?.terminal === stop.agent : f?.pane === stop.pane);
          const at = Math.max(0, stops.findIndex(isAt));
          const to = stops[(at + (c === "tabnext" ? 1 : stops.length - 1)) % stops.length];
          if (to.tab) run("tab.select", { id: to.tab.id });
          else if (to.agent) { choose(to.agent); run("pane.focus", { terminal: to.agent }); }
          else {
            if (active !== first) run("tab.select", { id: first.id });
            if (to.pane) run("pane.focus", { pane: to.pane });
          }
          continue;
        }
        if (c !== "zoom" || isPlain(shownSpace())) continue;
        const f = focused();
        const target = f?.pane ? "mc" : f?.terminal;
        setShared("fxZoom", zoomed() || !target ? null : target);
        cx.notify();
      }
    });
  }

  // Rewrites the layout when what it shows changes; the window follows the file.
  sync(cx, list, plain, rows) {
    const ids = list.map(a => a.address);
    let zoom = zoomed();
    if (plain || (zoom && zoom !== "mc" && !ids.includes(zoom))) zoom = null;
    const open = opened().filter(a => ids.includes(a));
    const lanes = Object.values(lanesOf(list)).map(l => l.length);
    const key = JSON.stringify([ids, zoom, open, focusOf(list).shown, lanes, plain, rows]);
    if (key === this.applied || this.busy || checking()) return;
    this.busy = true;
    cx.spawn(async (cx) => {
      try {
        const path = `${appHome()}/layouts/${shared("layout")}.json`;
        const text = await readTextFile(path);
        const doc = JSON.parse(text);
        const left = find(doc, "fx-left"), right = find(doc, "fx-right"), stack = find(doc, "fx-stack-list");
        const board = find(doc, "fx-board-card") ?? find(doc, "fx-board"), detail = find(doc, "fx-detail");
        if (!left || !right || !(stack || (board && detail))) return;
        const before = JSON.stringify(doc);
        if (stack) stack.children = list.map(i => entry(i, open, zoom));
        else {
          const { sel, shown } = focusOf(list);
          const most = Math.max(1, ...Object.values(lanesOf(list)).map(l => l.length));
          const bp = find(board, "fx-board").content?.props ?? {};
          board.background = panelKey(theme());
          if (bp.compact) board.size = { px: Object.values(lanesOf(list)).filter(l => l.length).reduce((h, l) => h + LINE_HEAD + l.length * LINE, TITLE + 4) };
          else if (!bp.vertical) board.size = { px: LANE_HEAD + most * (CARD_H + 6) + 6 };
          board.hidden = list.length === 0 || !!zoom;
          const cost = find(doc, "fx-cost-card"), idle = find(doc, "fx-idle-card");
          if (idle) {
            idle.hidden = !!zoom || (list.length > 0 && !rows);
            idle.size = list.length ? { px: Math.min(rows, ISSUES_MAX) } : undefined;
            idle.background = panelKey(theme());
          }
          if (cost) { cost.hidden = !!zoom; cost.background = panelKey(theme()); }
          detail.hidden = !shown;
          detail.border = { width: 1, color: "border" };
          detail.children = shown ? [
            { id: "fx-dh", type: "block", size: { px: 34 }, content: { mod: "fx-stack", props: { detail: sel.address, shown } } },
            { id: "fx-dt", type: "block", content: { terminal: shown } },
          ] : [];
        }
        right.hidden = plain || (!find(doc, "fx-idle-card") && list.length === 0) || zoom === "mc";
        left.hidden = !!zoom && zoom !== "mc";
        if (JSON.stringify(doc) !== before) await writeTextFile(path, JSON.stringify(doc, null, 2) + "\n", text);
        this.applied = key;
      } catch (e) {
        console.log(`fx-stack: ${e}`);
      } finally {
        this.busy = false;
        cx.notify();
      }
    });
  }

  // costs.json is rewritten by every fx merge; costs --live is the running agents' cost so far, and is slow.
  refreshCost(cx, live) {
    const space = shownSpace();
    if (!space || isPlain(space)) return;
    const folder = repoFolder(space);
    this.costFolder = folder;
    cx.spawn(async (cx) => {
      try {
        const dir = await costDir(space);
        const text = dir && await readTextFile(`${dir}/costs.json`);
        const data = text ? JSON.parse(text) : null;
        const prev = shared("fxCost");
        setShared("fxCostFlash", Boolean(data && prev?.folder === folder && prev.data && sum(data.issues, "total") > sum(prev.data.issues, "total")));
        setShared("fxCost", { folder, data });
        if (!data || !live || this.liveBusy) return;
        this.liveBusy = true;
        try {
          const r = await exec("bash", [data.fx, "costs", "--live"], { cwd: folder, on: space.machine, timeout: 60000 });
          setShared("fxLive", { folder, issues: Object.fromEntries(JSON.parse(r.stdout).map(i => [i.issue, i])) });
        } finally { this.liveBusy = false; }
      } catch (e) {
        console.log(`fx-stack cost: ${e}`);
      }
      cx.notify();
    });
  }

  refreshIssues(cx) {
    const space = shownSpace();
    if (!space || isPlain(space) || this.issuesBusy || !window()?.visible) return;
    const folder = repoFolder(space);
    this.issuesFolder = folder;
    this.issuesCostsUpdated = costsUpdated(folder);
    this.issuesBusy = true;
    cx.spawn(async (cx) => {
      try {
        const data = JSON.parse(await readTextFile(`${await costDir(space)}/costs.json`));
        const r = await exec("bash", [data.fx, "issues", "--json"], { cwd: folder, on: space.machine, timeout: 60000 });
        setShared("fxIssues", { folder, repository: data.repository, issues: JSON.parse(r.stdout) });
      } catch (e) {
        console.log(`fx-stack issues: ${e}`);
      } finally { this.issuesBusy = false; }
      cx.notify();
    });
  }

  figures() {
    const space = shownSpace(), folder = space && repoFolder(space);
    const c = shared("fxCost"), l = shared("fxLive");
    const issues = c?.folder === folder ? c.data?.issues ?? [] : [];
    const live = l?.folder === folder ? Object.values(l.issues) : [];
    const now = new Date();
    const days = Array.from({ length: 14 }, (_, i) => new Date(now.getFullYear(), now.getMonth(), now.getDate() - 13 + i));
    const merged = days.map(d => issues.filter(i => i.merged_at && new Date(i.merged_at).toDateString() === d.toDateString()));
    const per = merged.map(m => sum(m, "total"));
    return { issues, live, per, days, merged, unpriced: issues.filter(i => i.unpriced).length, flash: shared("fxCostFlash"),
      repository: c?.folder === folder ? c.data?.repository ?? null : null, newer: c?.folder === folder && c.data?.version > 1 };
  }

  idle(t) {
    const space = shownSpace(), folder = space && repoFolder(space);
    const known = shared("fxIssues"), issues = known?.folder === folder ? known.issues : [];
    if (issues.length) return v_flex().size_full().bg(t.panel)
      .child(cardTitle(t, "Issues", issues.length))
      .child(div().id("fx-issues").flex_1().min_h(0).flex().flex_col().px(6).pb(6).overflow_y_scroll()
      .children([...new Set(issues.map(i => i.stage))].sort((a, b) => stageRank(a) - stageRank(b)).map(stage => [stage, issues.filter(i => i.stage === stage)])
        .map(([stage, list]) => div().flex().flex_col()
          .child(h_flex().h(LINE_HEAD).flex_none().px(6).gap(6).items_end().pb(3).text_size(10).font_semibold().text_color(t.dim)
            .child(div().child((stage || "no stage").toUpperCase())).child(div().child(`${list.length}`)))
          .children(list.map(i => this.issueLine(t, known.repository, i, space))))));
    return v_flex().size_full().items_center().justify_center().gap(6).bg(t.panel).text_color(t.dim)
      .child(h_flex().gap(2).items_start().text_color(t.ansi5)
        .child(svg("mods/fx-stack/moon.svg").size(28))
        .child(div().text_size(13).font_semibold().child("zᶻz")))
      .child(div().text_size(12).child("Nothing running"));
  }

  issueLine(t, repository, { number, title, needs_you, next }, space) {
    const url = `https://github.com/${repository}/issues/${number}`;
    const skill = next.match(/\bfx:(triage|go) \d+/)?.[0];
    const mc = panes().find(p => p.tab === space.tabs[0]?.id && p.terminal);
    const app = mc && agents().find(a => a.address === mc.terminal)?.app;
    const ask = skill && app ? `${app === "claude-code" ? "/" : app === "codex" ? "$" : ""}${skill}` : null;
    return h_flex().id(`fx-i-${number}`).h(LINE).flex_none().px(6).gap(8).items_center().rounded(6).text_size(12).text_color(t.muted)
      .hover((e) => e.bg(t.hover).text_color(t.foreground)).cursor_pointer().tooltip(url)
      .on_click(() => exec("open", [url]))
      .child(div().w(7).h(7).rounded(4).flex_none().bg(needs_you ? t.ansi1 : t[ISSUE[number % ISSUE.length]]))
      .child(div().flex_none().min_w(28).font_semibold().text_color(t.foreground).child(`#${number}`))
      .child(div().flex_1().min_w(0).truncate().child(title))
      .child(div().flex_none().max_w(280).truncate().text_size(11).text_color(needs_you ? t.ansi1 : t.dim).child(next))
      .when(!!ask, (e) => e.child(div().id(`fx-ask-${number}`).flex_none().px(6).py(1).rounded(4).text_size(11)
        .bg(t.surface).text_color(t.foreground).hover((s) => s.bg(t.selected)).tooltip(`Ask Mission Control: ${ask}`)
        .on_mouse_down("left", (_e, cx) => cx.stop_propagation())
        .on_click((_e, cx) => {
          cx.stop_propagation();
          exec("hc", ["send", mc.terminal, ask], { on: space.machine });
          run("pane.focus", { pane: mc.pane });
        })
        .child(skill.startsWith("fx:go") ? "Go" : "Triage")));
  }

  cost(t) {
    const { issues, live, per, days, merged, unpriced, flash, repository, newer } = this.figures();
    if (newer) return v_flex().size_full().bg(t.panel).items_center().justify_center().text_size(12).text_color(t.muted).child("update fx");
    const tip = (i) => [`${days[i].toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short" })} · ${money(per[i])}`,
      ...merged[i].map(m => `#${m.issue} ${m.title} · ${m.unpriced ? ">" : ""}${money(m.total)}`)].join("\n");
    const top = Math.max(...per, 0.01);
    const big = (s) => div().text_size(15).font_semibold().text_color(flash ? t.ansi2 : t.foreground).child(s);
    const key = (color, name, v) => h_flex().gap(4).items_center().child(div().w(7).h(7).rounded(1).bg(color))
      .child(div().child(name)).child(div().text_color(t.foreground).child(money(v)));
    return v_flex().size_full().bg(t.panel).px(12).py(7).gap(5).text_color(t.muted)
      .child(h_flex().gap(6).items_end().text_size(12)
        .child(div().child("Today")).child(big(money(per[13])))
        .child(div().ml(6).child("Total")).child(big(`${unpriced ? ">" : ""}${money(sum(issues, "total"))}`))
        .child(div().child(unpriced ? `· ${unpriced} unpriced` : `· ${issues.length} merged`))
        .child(div().flex_1())
        .when(live.length > 0, (e) => e.child(h_flex().gap(4).child(div().text_color(t.foreground).child(`+${money(sum(live, "usd"))}`)).child(div().child("in flight"))))
        .when(!!repository, (e) => e.child(h_flex().id("fx-repo").flex_none().ml(8).gap(5).items_center().px(5).py(1).rounded(4).cursor_pointer()
          .text_color(t.dim).hover((s) => s.bg(t.hover).text_color(t.foreground)).tooltip(`Open ${repository} on GitHub`)
          .on_click(() => exec("open", [`https://github.com/${repository}`]))
          .child(svg("mods/fx-stack/github.svg").size(13)).child(div().text_size(11).child(repository.split("/")[1])))))
      .child(h_flex().gap(12).items_end().text_size(11)
        .child(h_flex().flex_1().h(18).gap(2).children(per.map((v, i) =>
          v_flex().id(`fx-day-${i}`).flex_1().h_full().justify_end().tooltip(tip(i))
            .child(div().h(Math.max(2, Math.round(v / top * 18))).rounded(1).bg(i === 13 ? t.ansi5 : v ? t.dim : t.border)))))
        .child(key(t.ansi3, "Build", sum(issues, "build")))
        .child(key(t.ansi6, "Review", sum(issues, "review"))));
  }

  render(cx) {
    const t = legible(theme());
    t.panel = t[panelKey(t)];
    const p = props() ?? {};
    if (p.cost) return this.cost(t);
    if (p.idle) return this.idle(t);
    if (p.terminal) return this.header(t, p.terminal);
    if (p.detail) return this.detail(t, p.detail, p.shown, cx);
    if (p.board) return this.board(t, others(shownSpace()));
    if (p.title) {
      const space = shownSpace();
      if (space && repoFolder(space) !== this.costFolder && !checking()) this.refreshCost(cx, true);
      return this.mission(t);
    }
    const space = shownSpace();
    const list = others(space);
    if (p.bar) return this.heading(t, space?.name ?? "").pl(16);
    if (!p.sync) return this.heading(t, `Agents · ${list.filter(i => !isReview(i.labels)).length}`);
    // The column starts hidden and hidden mods never start, so an always-shown copy keeps it in step.
    // An agent's tab is shown on the right, so the left keeps mission control when herdr selects one
    // (agent.next, a click in the sidebar): the right shows that agent and gets the keyboard instead.
    const plain = isPlain(space);
    const first = space?.tabs[0], active = space?.tabs.find(x => x.active);
    if (!plain && first && active && active !== first && !scratchTabs(space).some(x => x.id === active.id)) {
      const agent = tabTerminals(space).find(i => i.tab.id === active.id)?.address;
      if (agent) { choose(agent); }
      run("tab.select", { id: first.id });
      if (agent) run("pane.focus", { terminal: agent });
    }
    const folder = space && repoFolder(space), known = shared("fxIssues");
    if (space && (folder !== this.issuesFolder || costsUpdated(folder) !== this.issuesCostsUpdated) && !checking()) this.refreshIssues(cx);
    const issues = known?.folder === folder ? known.issues : [];
    // The title, pb(6) padding and the card's 1 px border, top and bottom.
    const rows = issues.length && new Set(issues.map(i => i.stage)).size * LINE_HEAD + issues.length * LINE + TITLE + 8;
    this.sync(cx, plain ? [] : list, plain, rows);
    return div();
  }

  // This heading stands in for the main layout's tab bar: it is the title bar, so it leaves room
  // for macOS's window buttons when the sidebar doesn't, and brings a hidden sidebar back.
  mission(t) {
    const space = shownSpace(), plain = isPlain(space);
    const root = layout(), sidebar = find(root, "sidebar"), margin = find(root, "sheet-left-margin"), w = window();
    if (margin && Boolean(margin.hidden) === Boolean(sidebar?.hidden))
      run(sidebar?.hidden ? "layout.show" : "layout.hide", { id: "sheet-left-margin" });
    const lights = w?.platform === "macos" && w.titlebar === "none" && !w.fullscreen && root?.traffic_lights
      ? Math.max(0, (root.traffic_lights[0] + 64) / settings().zoom - (sidebar?.hidden ? 0 : sidebar?.size?.px ?? 0))
      : 0;
    return h_flex().size_full().pl(Math.max(12, lights)).pr(12).gap(8).items_center().bg(t.chrome)
      .when(!!sidebar?.hidden, (el) => el.child(div().id("fx-show-sidebar").flex_none().p(3).rounded(4).text_color(t.dim)
        .hover((s) => s.bg(t.hover).text_color(t.foreground))
        .on_mouse_down("left", (_e, cx) => cx.stop_propagation())
        .on_click(() => { run("layout.show", { id: "sidebar" }); run("layout.hide", { id: "sheet-left-margin" }); })
        .child(svg("mods/workspace-chrome/sidebar.svg").size(15))))
      .when(!!space, (el) => el.child(h_flex().flex_none().gap(7).items_center()
        .child(div().w(10).h(10).rounded(3).bg(spaceColor(t, space)))
        .child(div().text_size(14).font_semibold().text_color(spaceColor(t, space)).child(space?.name ?? ""))))
      .when(!plain, (el) => el.child(div().id("fx-mc-tab").flex_none().cursor_pointer().child(h_flex().gap(8).items_center()
        .child(div().text_size(14).font_semibold().text_color(t.foreground).child(p_title())))
        .on_mouse_down("left", (_e, cx) => cx.stop_propagation())
        .on_click(() => space?.tabs[0] && run("tab.select", { id: space.tabs[0].id }))))
      .children((plain ? space.tabs : scratchTabs(space)).map(tab => this.tabChip(t, tab)))
      .child(div().flex_1())
      .child(div().id("fx-new-tab").flex_none().p(3).rounded(4).text_color(t.dim)
        .hover((s) => s.bg(t.hover).text_color(t.foreground))
        .on_mouse_down("left", (_e, cx) => cx.stop_propagation())
        .on_click(() => run("tab.new", {}))
        .child(svg("mods/workspace-chrome/plus.svg").size(14)))
      .when(!!space, (el) => el.child(this.fxSwitch(t, space, plain)))
      .when(!plain, (el) => el.child(this.zoomButton(t, "mc")));
  }

  fxSwitch(t, space, plain) {
    return div().id("fx-switch").flex_none().p(3).rounded(4).text_color(plain ? t.dim : t.foreground)
      .hover((s) => s.bg(t.hover).text_color(t.foreground))
      .tooltip(plain ? "Show the fx panel in this space" : "Hide the fx panel in this space")
      .on_mouse_down("left", (_e, cx) => cx.stop_propagation())
      .on_click(() => {
        setShared("fxPlain", { ...(shared("fxPlain") ?? {}), [space.id]: !plain });
        // The agent selected on the right goes out of sight, so the keyboard goes back to the first tab.
        const mc = !plain && panes().find(p => p.tab === space.tabs[0]?.id && p.terminal);
        if (mc) run("pane.focus", { pane: mc.pane });
      })
      .child(svg("mods/workspace-chrome/panel-right.svg").size(15));
  }

  tabChip(t, tab) {
    return div().id(`fx-tab-${tab.id}`).flex_none().px(8).py(2).rounded(6).text_size(12)
      .bg(tab.active ? t.selected : t.chrome).text_color(tab.active ? t.foreground : t.muted)
      .hover((s) => s.bg(t.hover).text_color(t.foreground))
      .on_mouse_down("left", (_e, cx) => cx.stop_propagation())
      .on_click(() => run("tab.select", { id: tab.id }))
      .child(tab.name);
  }

  heading(t, text) {
    return h_flex().size_full().px(12).items_center().justify_between().bg(t.chrome).text_size(12).text_color(t.muted)
      .child(div().truncate().child(text));
  }

  zoomButton(t, target) {
    const on = zoomed() === target;
    return div().id(`fx-z-${target}`).flex_none().p(3).rounded(4).text_color(t.dim)
      .hover((s) => s.bg(t.hover).text_color(t.foreground))
      .on_mouse_down("left", (_e, cx) => cx.stop_propagation())
      .on_click((_e, cx) => {
        cx.stop_propagation();
        setShared("fxZoom", on ? null : target);
        if (!on && target !== "mc") run("pane.focus", { terminal: target });
      })
      .child(svg(`mods/pane/${on ? "unzoom" : "zoom"}.svg`).size(14));
  }

  statusBits(t, status, since, el) {
    const blocked = status === "blocked", done = status === "done";
    const label = blocked ? "needs you" : status ?? "";
    return el
      .when(status === "working", (e) => e.child(svg("mods/workspace-chrome/spinner.svg").size(13).flex_none().text_color(t.working ?? t.accent).spin(900)))
      .when(blocked, (e) => e.child(svg("mods/fx-stack/bell.svg").size(13).flex_none().text_color(t.ansi1).loop("opacity", { from: 0.2, to: 1, period: 1000 })))
      .when(done, (e) => e.child(svg("mods/workspace-chrome/circle-check.svg").size(13).flex_none().text_color(t.accent)))
      .child(div().flex_none().text_color(blocked ? t.ansi1 : done ? t.accent : t.dim).when(blocked, (d) => d.font_semibold())
        .child(`${label}${since ? ` · ${ago(since)}` : ""}`));
  }

  // A lane per state, a card per agent; the selected card's agent is the one in the right pane.
  board(t, list) {
    const sel = selected(list)?.address, lanes = lanesOf(list);
    if (props()?.compact) return div().id("fx-board").size_full().flex().flex_col().px(4).bg(t.panel)
      .child(cardTitle(t, "Agents", list.filter(i => !isReview(i.labels)).length).px(8))
      .children(LANES.filter(([key]) => lanes[key].length).map(([key, name]) => div().flex().flex_col()
        .child(h_flex().h(LINE_HEAD).flex_none().px(6).gap(6).items_end().pb(3).text_size(10).font_semibold()
          .text_color(t[LANE_INK[key]]).child(div().w(10).h(2).mb(4).rounded(1).bg(t[LANE_INK[key]])).child(name.toUpperCase()))
        .children(lanes[key].map(i => this.line(t, i, i.address === sel)))));
    if (props()?.vertical) return div().id("fx-board").size_full().flex().flex_col().gap(4).px(8).py(8).overflow_y_scroll().bg(t.chrome)
      .children(LANES.map(([key, name]) => div().flex().flex_col().gap(6)
        .child(this.laneHead(t, key, name, lanes[key].length))
        .children(lanes[key].map(i => this.card(t, i, i.address === sel)))));
    return h_flex().size_full().gap(8).px(8).pb(6).items_start().bg(t.chrome)
      .children(LANES.map(([key, name]) => div().flex_1().min_w(0).flex().flex_col().gap(6)
        .child(this.laneHead(t, key, name, lanes[key].length))
        .children(lanes[key].map(i => this.card(t, i, i.address === sel)))));
  }

  line(t, { address, labels, rev }, on) {
    const st = stateOf(address), r = rev && stateOf(rev.address);
    const shown = r && st.status !== "working" && r.status === "working" ? r : st;
    const color = issueColor(labels) ? t[issueColor(labels)] : t.dim;
    const s = shown.status;
    const lv = shared("fxLive"), spent = !isReview(labels) && lv?.folder === (shownSpace() && repoFolder(shownSpace())) ? lv.issues[labels["fx.issue"]]?.usd : null;
    return h_flex().id(`fx-l-${address}`).h(LINE).flex_none().px(6).gap(8).items_center().rounded(6).text_size(12)
      .bg(on ? `${color.slice(0, 7)}1a` : t.panel).text_color(on ? t.foreground : t.muted).hover((e) => e.bg(t.hover)).cursor_pointer()
      .on_click(() => { choose(address); run("pane.focus", { terminal: address }); })
      .child(div().w(7).h(7).rounded(4).flex_none().bg(color))
      .when(!!labels["fx.issue"], (e) => e.child(div().flex_none().min_w(28).font_semibold().text_color(t.foreground).child(`#${labels["fx.issue"]}`)))
      .child(div().flex_1().truncate().child(titleOf(st, address)))
      .when(shown === r, (e) => e.child(svg("mods/fx-stack/eye.svg").size(12).flex_none().text_color(t.dim)))
      .when(s === "working", (e) => e.child(svg("mods/workspace-chrome/spinner.svg").size(12).flex_none().text_color(t.working ?? t.accent).spin(900)))
      .when(s === "blocked", (e) => e.child(svg("mods/fx-stack/bell.svg").size(12).flex_none().text_color(t.ansi1).loop("opacity", { from: 0.2, to: 1, period: 1000 })))
      .when(s === "done", (e) => e.child(svg("mods/workspace-chrome/circle-check.svg").size(12).flex_none().text_color(t.accent)))
      .when(spent != null, (e) => e.child(div().flex_none().text_size(11).text_color(t.dim).child(money(spent))))
      .child(div().flex_none().w(26).text_size(11).text_color(t.dim).child(shown.agent?.since ? ago(shown.agent.since) : ""));
  }

  laneHead(t, key, name, n) {
    return h_flex().h(LANE_HEAD - 6).flex_none().gap(6).items_end().text_size(11).text_color(key === "blocked" && n ? t.ansi1 : t.dim)
      .child(div().font_semibold().child(name.toUpperCase())).child(div().child(`${n || ""}`));
  }

  card(t, { address, labels, rev }, on) {
    const st = stateOf(address), shown = rev && st.status !== "working" && stateOf(rev.address).status === "working" ? stateOf(rev.address) : st;
    const color = issueColor(labels) ? t[issueColor(labels)] : t.dim;
    return div().id(`fx-c-${address}`).h(CARD_H).px(10).py(6).flex().flex_col().justify_between().rounded(8)
      .bg(on ? t.selected : t.background).border_1().border_color(on ? t.accent : t.border)
      .hover((s) => s.border_color(t.accent)).cursor_pointer()
      .on_click(() => { choose(address); run("pane.focus", { terminal: address }); })
      .child(this.statusBits(t, shown.status, shown.agent?.since,
        h_flex().gap(6).items_center().text_size(11)
          .child(div().w(7).h(7).rounded(4).flex_none().bg(color))
          .when(!!labels["fx.issue"], (e) => e.child(div().font_semibold().text_color(t.foreground).child(`#${labels["fx.issue"]}`)))
          .child(div().flex_1())
          .when(!!rev, (e) => e.child(svg("mods/fx-stack/eye.svg").size(12).flex_none().text_color(t.dim)))))
      .child(div().truncate().text_size(12).text_color(on ? t.foreground : t.muted).child(titleOf(st, address)));
  }

  // The selected agent's bar: the switch shows its reviewer in the same place.
  detail(t, address, shown, cx) {
    const list = others(shownSpace());
    const st = stateOf(address), labels = st.labels, rev = reviewerOf(list, labels);
    const repo = labels["fx.repo"], issue = labels["fx.issue"];
    const pr = repo && issue ? this.pullRequest(cx, repo, issue) : null;
    const link = (id, text, url) => div().id(id).flex_none().px(6).py(1).rounded(4).text_size(11).text_color(t.dim).cursor_pointer()
      .hover((s) => s.bg(t.hover).text_color(t.foreground)).tooltip(url).on_click(() => exec("open", [url])).child(text);
    const view = shown === address ? "agent" : "review";
    const color = issueColor(labels) ? t[issueColor(labels)] : t.dim;
    const seg = (name, text, extra) => div().id(`fx-seg-${name}`).px(8).py(2).rounded(5).text_size(11)
      .bg(view === name ? t.selected : t.surface).text_color(view === name ? t.foreground : t.muted)
      .hover((s) => s.text_color(t.foreground))
      .on_click(() => setShared("fxView", name))
      .child(h_flex().gap(5).items_center().child(text).when(!!extra, (e) => e.child(extra)));
    const revStatus = rev && stateOf(rev.address).status;
    const shownState = stateOf(shown);
    return this.statusBits(t, shownState.status, shownState.agent?.since,
      h_flex().size_full().px(12).gap(8).items_center().bg(`${color.slice(0, 7)}0f`).text_size(12).text_color(t.foreground)
        .child(div().w(7).h(7).rounded(4).flex_none().bg(color))
        .when(!!labels["fx.issue"], (e) => e.child(div().flex_none().font_semibold().text_color(color).child(`#${labels["fx.issue"]}`)))
        .child(div().flex_1().truncate().text_color(t.muted).child(titleOf(st, address)))
        .when(!!(repo && issue), (e) => e.child(link("fx-issue-link", "Issue", `https://github.com/${repo}/issues/${issue}`)))
        .when(!!pr, (e) => e.child(link("fx-pr-link", `PR #${pr?.number}`, pr?.url)))
        .when(!!rev, (e) => e.child(h_flex().flex_none().gap(2).p(2).rounded(7).bg(t.surface)
          .child(seg("agent", "Agent"))
          .child(seg("review", "Review", revStatus === "working" || revStatus === "blocked"
            ? div().w(5).h(5).rounded(3).bg(revStatus === "blocked" ? t.ansi1 : t.working ?? t.accent) : null)))))
      .child(this.zoomButton(t, shown));
  }

  pullRequest(cx, repo, issue) {
    const key = `${repo}#${issue}`, known = (shared("fxPr") ?? {})[key];
    if (!checking() && !this.prBusy && (!known || Date.now() - known.at > 60000)) {
      this.prBusy = true;
      cx.spawn(async (cx) => {
        try {
          const r = await exec("gh", ["issue", "view", issue, "-R", repo, "--json", "closedByPullRequestsReferences",
            "-q", ".closedByPullRequestsReferences[-1] // empty"], { on: shownSpace()?.machine, timeout: 30000 });
          const pr = r.stdout.trim() ? JSON.parse(r.stdout) : null;
          setShared("fxPr", { ...(shared("fxPr") ?? {}), [key]: { at: Date.now(), pr: pr && { number: pr.number, url: pr.url } } });
        } catch (e) {
          console.log(`fx-stack pr: ${e}`);
        } finally { this.prBusy = false; }
        cx.notify();
      });
    }
    return known?.pr ?? null;
  }

  header(t, address) {
    const st = stateOf(address), { agent, status, labels } = st;
    const issue = labels["fx.issue"];
    const review = isReview(labels);
    const title = titleOf(st, address);
    const dot = issueColor(labels) ? t[issueColor(labels)] : t.dim;
    // Issue colour is one dot; status is text colour, with a faint red wash only when it needs you.
    const blocked = status === "blocked", done = status === "done", idle = !status || status === "idle";
    const open = opened().includes(address);
    const label = blocked ? "needs you" : status ?? "";
    const statusInk = blocked ? t.ansi1 : done ? t.accent : t.dim;
    const focus = focused()?.terminal === address;
    return h_flex().id(`fx-h-${address}`).size_full().px(review ? 8 : 12).gap(8).items_center()
      .bg(blocked ? `${t.ansi1.slice(0, 7)}26` : review ? t.surface : t.background)
      .border_b(focus ? 2 : 0).border_color(t.accent)
      .text_size(review ? 11 : 12).text_color(idle ? t.muted : t.foreground).hover((s) => s.bg(t.hover))
      .on_click(() => review
        ? setShared("fxOpen", open ? opened().filter(a => a !== address) : [...opened(), address])
        : run("pane.focus", { terminal: address }))
      .when(review, (el) => el.child(div().flex_none().text_color(t.dim).child(open ? "▾" : "▸"))
        .child(svg("mods/fx-stack/eye.svg").size(13).flex_none().text_color(dot)))
      .when(!review, (el) => el.child(div().w(7).h(7).rounded(4).flex_none().bg(dot)))
      .when(!!issue, (el) => el.child(div().flex_none().font_semibold().child(`#${issue}`)))
      .when(review, (el) => el.child(div().flex_none().text_color(t.dim).child("review")))
      .child(div().flex_1().truncate().text_color(t.muted).child(review ? "" : title))
      .when(status === "working", (el) => el.child(svg("mods/workspace-chrome/spinner.svg").size(14).flex_none().text_color(t.working ?? t.accent).spin(900)))
      .when(blocked, (el) => el.child(svg("mods/fx-stack/bell.svg").size(14).flex_none().text_color(t.ansi1).loop("opacity", { from: 0.2, to: 1, period: 1000 })))
      .when(done, (el) => el.child(svg("mods/workspace-chrome/circle-check.svg").size(14).flex_none().text_color(t.accent)))
      .child(div().flex_none().text_color(statusInk).when(blocked, (d) => d.font_semibold())
        .child(`${label}${agent?.since ? ` · ${ago(agent.since)}` : ""}`))
      .child(this.zoomButton(t, address));
  }
}
