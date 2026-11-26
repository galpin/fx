# Draws the README's picture of a feature going through fx, as docs/workflow-light.svg and
# docs/workflow-dark.svg. Change it here, then run: python3 docs/workflow.py docs
import sys
W, H = 960, 336
PAL = {
  'light': dict(band='#f6f8fa', lane='#57606a', card='#ffffff', stroke='#d0d7de', text='#1f2328', muted='#59636e',
                you='#fff8c5', youstroke='#d4a72c', arrow='#8c959f', loop='#bc4c00', badge='#0969da', badgetext='#ffffff'),
  'dark':  dict(band='#161b22', lane='#9198a1', card='#0d1117', stroke='#3d444d', text='#f0f6fc', muted='#9198a1',
                you='#2e2509', youstroke='#9e6a03', arrow='#656c76', loop='#f0883e', badge='#1f6feb', badgetext='#ffffff'),
}
LANES = [('You', 'with your own agent', 0), ('fx #43', 'the change agent, in its own tab', 112), ('review #43', 'a fresh agent, in another tab', 224)]
CW, CH = 118, 62
X = [75 + 135 * i for i in range(7)]
def cy(lane): return LANES[lane][2] + 62
CARDS = [  # column, lane, badge, title, lines, yours
  (0, 0, '1', 'fx:new', ['files issue #43', 'and triages it'], False),
  (1, 0, '2', 'fx:go 43', ['makes its worktree', 'and opens its tab'], False),
  (2, 1, '3', 'proposes', ['OpenSpec, in a', 'draft pull request'], False),
  (3, 0, '', 'you approve', ['in its tab'], True),
  (4, 1, '4', 'builds', ['checks, verify skill,', 'then tidies it'], False),
  (5, 2, '5', 'reviews', ['posts its verdict', 'on the pull request'], False),
  (6, 0, '6', 'fx:merge 43', ['one commit, then', 'it all goes'], True),
]
def esc(s): return s.replace('&', '&amp;').replace('<', '&lt;')
def svg(theme):
  p = PAL[theme]
  o = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" font-family="-apple-system, BlinkMacSystemFont, \'Segoe UI\', Helvetica, Arial, sans-serif">',
       f'<title>How a feature goes through fx in herdr</title>',
       '<defs>',
       f'<marker id="a" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="{p["arrow"]}"/></marker>',
       f'<marker id="l" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="{p["loop"]}"/></marker>',
       '</defs>']
  for name, sub, y in LANES:
    o.append(f'<rect x="0" y="{y}" width="{W}" height="104" rx="10" fill="{p["band"]}"/>')
    o.append(f'<text x="14" y="{y+20}" font-size="12" font-weight="600" fill="{p["lane"]}">{esc(name)}<tspan font-weight="400" dx="6">{esc(sub)}</tspan></text>')
  def at(col, lane, side, shift=0):
    x, y = X[col], cy(lane)
    return {'r': (x + CW/2, y), 'l': (x - CW/2, y), 't': (x + shift, y - CH/2), 'b': (x + shift, y + CH/2)}[side]
  def link(a, b, color='arrow', mark='a', dash=False):
    (x1, y1), (x2, y2) = a, b
    if y1 == y2:
      d = f'M{x1},{y1} L{x2 - 2},{y2}'
    else:
      my = (y1 + y2) / 2; end = y2 - 2 if y2 > y1 else y2 + 2
      d = f'M{x1},{y1} C{x1},{my} {x2},{my} {x2},{end}'
    o.append(f'<path d="{d}" fill="none" stroke="{p[color]}" stroke-width="1.6"' + (' stroke-dasharray="5 4"' if dash else '') + f' marker-end="url(#{mark})"/>')
  third = CW / 4
  link(at(0,0,'r'), at(1,0,'l'))
  link(at(1,0,'b'), at(2,1,'t', -third))
  link(at(2,1,'t', third), at(3,0,'b', -third))
  link(at(3,0,'b', third), at(4,1,'t', -third))
  link(at(4,1,'b', third), at(5,2,'t', -third))
  link(at(5,2,'t', third), at(6,0,'b'))
  # findings go back from the review's left side to the build
  x1, y1 = at(5,2,'l'); x2, y2 = at(4,1,'b', -third)
  o.append(f'<path d="M{x1},{y1} C{x2},{y1} {x2},{y1} {x2},{y2 + 2}" fill="none" stroke="{p["loop"]}" stroke-width="1.6" stroke-dasharray="5 4" marker-end="url(#l)"/>')
  o.append(f'<text x="{x2 - 8}" y="{y1 - 6}" font-size="11" fill="{p["loop"]}" text-anchor="end" font-weight="600">findings</text>')
  cx, cy_ = at(5,2,'t', third)
  o.append(f'<text x="{cx + 8}" y="{cy_ - 14}" font-size="11" fill="{p["muted"]}" font-weight="600">clean</text>')
  for col, lane, badge, title, lines, yours in CARDS:
    x, y = X[col] - CW/2, cy(lane) - CH/2
    fill, stroke = (p['you'], p['youstroke']) if yours else (p['card'], p['stroke'])
    o.append(f'<rect x="{x}" y="{y}" width="{CW}" height="{CH}" rx="8" fill="{fill}" stroke="{stroke}"/>')
    tx = x + 10
    if badge:
      o.append(f'<circle cx="{x+17}" cy="{y+17}" r="8.5" fill="{p["badge"]}"/>')
      o.append(f'<text x="{x+17}" y="{y+21}" font-size="11" font-weight="700" fill="{p["badgetext"]}" text-anchor="middle">{badge}</text>')
      tx = x + 31
    o.append(f'<text x="{tx}" y="{y+21.5}" font-size="12.5" font-weight="600" fill="{p["text"]}">{esc(title)}</text>')
    for i, line in enumerate(lines):
      o.append(f'<text x="{x+10}" y="{y+39 + i*14}" font-size="11" fill="{p["muted"]}">{esc(line)}</text>')
  o.append('</svg>')
  return '\n'.join(o) + '\n'
for theme in PAL:
  open(f'{sys.argv[1]}/workflow-{theme}.svg', 'w').write(svg(theme))
