// Draws the proof wheel from window.WHEEL (tools/site/wheel.py). Every dot is a declaration the checker admitted.
(function () {
  const W = window.WHEEL, cv = document.getElementById('wheel'), tip = document.getElementById('wheel-tip'), say = document.getElementById('wheel-say');
  if (!W || !cv) return;
  const css = getComputedStyle(document.documentElement), v = n => css.getPropertyValue(n).trim();
  const LAYER = [v('--signal'), v('--accent'), v('--highlight'), v('--info'), v('--line-strong')];
  const GOLD = '#b98a2f', BG = v('--bg'), FG = v('--fg'), MUTED = v('--fg-muted'), LINE = v('--line');
  const n = W.names.length, F = W.fns.length, T = Math.PI * 2;
  const usedBy = new Uint32Array(n); W.edges.forEach(e => e.forEach(j => usedBy[j]++));
  // sectors: the angle grows with the number of declarations, but less than in proportion, so that small ones stay visible
  const count = W.sectors.map((_, s) => W.sec.reduce((a, x) => a + (x === s), 0)), weight = count.map((c, s) => Math.pow(c, 0.5) * (W.sectors[s][0] === 4 ? 0.45 : 1) + 5), sum = weight.reduce((a, b) => a + b, 0);
  const GAP = 0.014, start = []; let at = -Math.PI / 2;
  weight.forEach((w, s) => { const a = w / sum * T; start[s] = [at + GAP / 2, at + a - GAP / 2]; at += a; });
  // rings: steps from the code. Each slice shares its length among its own rings by what they hold
  const maxD = 14, dep = W.depth.map(d => Math.min(d || maxD, maxD)), per = W.sectors.map(() => new Array(maxD + 1).fill(0)); dep.forEach((d, k) => per[W.sec[k]][d]++);
  const IN = 0.27, OUT = 0.93, ring = per.map(p => {
    const w = p.map((c, d) => c ? Math.pow(c, 0.62) + 3 : 0), t = w.reduce((a, b) => a + b, 0), out = [IN]; for (let d = 1; d <= maxD; d++) out[d] = out[d - 1] + w[d] / t * (OUT - IN); return out;
  });
  const X = new Float32Array(n + F), Y = new Float32Array(n + F), R = new Float32Array(n + F), cell = {};
  for (let k = 0; k < n; k++) (cell[W.sec[k] * 32 + dep[k]] ||= []).push(k);
  for (const key in cell) {
    const s = key >> 5, d = key & 31, ks = cell[key], [a, b] = start[s], r0 = ring[s][d - 1], r1 = ring[s][d];
    ks.forEach((k, i) => {
      const t = (i + 0.5) / ks.length, u = (i * 0.6180339887 + 0.31) % 1, h = Math.abs(Math.sin(k * 12.9898) * 43758.5453) % 1, ang = a + (b - a) * (0.03 + 0.94 * t), r = r0 + (r1 - r0) * (0.03 + 0.94 * (0.7 * u + 0.3 * h));
      X[k] = Math.cos(ang) * r; Y[k] = Math.sin(ang) * r; R[k] = Math.min(3.6, 0.75 + 0.42 * Math.log2(1 + usedBy[k]));
    });
  }
  for (let i = 0; i < F; i++) { const r = 0.055 + (IN - 0.075) * Math.sqrt((i + 0.5) / F), a = i * 2.39996323; X[n + i] = Math.cos(a) * r; Y[n + i] = Math.sin(a) * r; R[n + i] = 1.5; }
  const gold = new Set(W.gold), head = new Map(Object.entries(W.head).map(([k, t]) => [+k, t]));
  let size, dpr, ctx, lit = null, picked = null;
  const P = k => [size / 2 + X[k] * size / 2, size / 2 + Y[k] * size / 2];
  const arcText = (s, a0, a1, r) => {
    const mid = (a0 + a1) / 2, flip = Math.sin(mid) > 0.15; ctx.save(); ctx.translate(size / 2, size / 2); ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
    const ws = [...s].map(c => ctx.measureText(c).width), tot = ws.reduce((x, y) => x + y, 0); let a = mid + (flip ? 1 : -1) * tot / 2 / r;
    [...s].forEach((c, i) => { const da = ws[i] / r; a += (flip ? -1 : 1) * da / 2; ctx.save(); ctx.rotate(a); ctx.translate(r, 0); ctx.rotate(flip ? -Math.PI / 2 : Math.PI / 2); ctx.fillText(c, 0, 0); ctx.restore(); a += (flip ? -1 : 1) * da / 2; });
    ctx.restore();
  };
  const diamond = (x, y, r) => { ctx.beginPath(); ctx.moveTo(x, y - r); ctx.lineTo(x + r, y); ctx.lineTo(x, y + r); ctx.lineTo(x - r, y); ctx.closePath(); ctx.fill(); ctx.stroke(); };
  function draw() {
    const S = size / 1000; ctx.setTransform(dpr, 0, 0, dpr, 0, 0); ctx.clearRect(0, 0, size, size);
    W.sectors.forEach(([layer, name], s) => {
      const [a, b] = start[s], c = size / 2; ctx.fillStyle = LAYER[layer];
      if (s % 2) { ctx.globalAlpha = 0.045; ctx.beginPath(); ctx.arc(c, c, OUT * c, a, b); ctx.arc(c, c, IN * c, b, a, true); ctx.fill(); }
      ctx.globalAlpha = 0.32; ctx.beginPath(); ctx.arc(c, c, 0.958 * c, a, b); ctx.arc(c, c, 0.938 * c, b, a, true); ctx.fill(); ctx.globalAlpha = 1;
      ctx.fillStyle = FG; const fs = Math.max(8.5, 12.5 * S); ctx.font = `500 ${fs}px Outfit, sans-serif`;
      if (ctx.measureText(name).width < (b - a) * 0.98 * c + 14 * S) arcText(name, a, b, 0.98 * c);
    });
    ctx.strokeStyle = LINE; ctx.lineWidth = 0.6; for (let d = 0; d <= 6; d++) { ctx.beginPath(); ctx.arc(size / 2, size / 2, (IN + (OUT - IN) * d / 6) * size / 2, 0, T); ctx.stroke(); }
    const dot = (k, c, a) => { const [x, y] = P(k); ctx.globalAlpha = a; ctx.fillStyle = c; ctx.beginPath(); ctx.arc(x, y, R[k] * Math.max(0.62, S) * (lit && a > 0.5 ? 1.15 : 1), 0, T); ctx.fill(); };
    for (let k = 0; k < n; k++) { const L = W.sectors[W.sec[k]][0]; if (!lit || !lit.has(k)) dot(k, LAYER[L], lit ? 0.07 : L === 4 ? 0.55 : 0.72); }
    for (let i = 0; i < F; i++) dot(n + i, LAYER[0], lit && !lit.has(n + i) ? 0.08 : 0.8);
    if (lit) for (const base of [true, false]) for (const k of lit) if (k < n) { const L = W.sectors[W.sec[k]][0]; if ((L === 4) === base) dot(k, LAYER[L], base ? 0.5 : 0.95); }
    ctx.strokeStyle = BG; ctx.lineWidth = 1; ctx.fillStyle = GOLD;
    for (const k of gold) { ctx.globalAlpha = lit && !lit.has(k) ? 0.12 : 0.95; diamond(...P(k), 4.4 * Math.max(0.7, S)); }
    for (const k of head.keys()) { ctx.globalAlpha = lit && !lit.has(k) ? 0.2 : 1; diamond(...P(k), 9 * Math.max(0.7, S)); }
    if (picked !== null) { const [x, y] = P(picked); ctx.globalAlpha = 1; ctx.strokeStyle = FG; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(x, y, 11 * Math.max(0.7, S), 0, T); ctx.stroke(); }
    ctx.globalAlpha = 1; ctx.fillStyle = BG; ctx.beginPath(); ctx.arc(size / 2, size / 2, 0.05 * size / 2, 0, T); ctx.fill();
    ctx.fillStyle = FG; ctx.font = `600 ${Math.max(9, 15 * S)}px Outfit, sans-serif`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
    const w = ctx.measureText('rattle-ssz').width; ctx.fillStyle = BG; ctx.fillRect(size / 2 - w / 2 - 5, size / 2 - 11 * S, w + 10, 22 * S); ctx.fillStyle = FG; ctx.fillText('rattle-ssz', size / 2, size / 2);
  }
  function cone(k) { const s = new Set([k]), q = [k]; (k >= n ? W.fns[k - n][2] : W.edges[k]).forEach(j => { if (!s.has(j)) { s.add(j); q.push(j); } }); while (q.length) { const x = q.pop(); if (x >= n) continue; for (const j of W.edges[x]) if (!s.has(j)) { s.add(j); q.push(j); } } return s; }
  const label = k => k >= n ? W.fns[k - n][1] : W.names[k].replace(/^Rattle\.ssz\./, '').replace(/^ml\./, '');
  const kind = k => k >= n ? 'Contract of a function in ' + W.fns[k - n][0] : head.has(k) ? 'Headline theorem' : gold.has(k) ? 'Theorem behind the EthLib coverage' : W.sectors[W.sec[k]][1];
  function pick(k) {
    picked = k; lit = k === null ? null : cone(k); draw();
    document.querySelectorAll('[data-wheel]').forEach(b => b.setAttribute('aria-pressed', String(k !== null && +b.dataset.wheel === k)));
    if (k === null) { say.textContent = 'Point at a dot to read its name. Click it to see everything it rests on.'; return; }
    let e = 0; for (const j of lit) if (j < n && W.sectors[W.sec[j]][0] === 3) e++;
    say.innerHTML = ''; const b = document.createElement('strong'); b.textContent = head.get(k) || label(k); say.append(b, ` rests on ${(lit.size - 1).toLocaleString('en')} declarations, ${e.toLocaleString('en')} of them EthLib’s. All are checked.`);
  }
  function near(ev) { const r = cv.getBoundingClientRect(), x = ev.clientX - r.left, y = ev.clientY - r.top; let best = null, bd = 144; for (let k = 0; k < n + F; k++) { const [px, py] = P(k), big = head.has(k) ? 60 : gold.has(k) ? 14 : 0, d = (px - x) ** 2 + (py - y) ** 2 - big; if (d < bd) { bd = d; best = k; } } return best; }
  cv.addEventListener('pointermove', ev => { const k = near(ev); if (k === null) { tip.hidden = true; return; } tip.hidden = false; tip.innerHTML = ''; const a = document.createElement('b'), c = document.createElement('span'); a.textContent = head.get(k) || label(k); c.textContent = kind(k) + (k < n ? `. Used by ${usedBy[k].toLocaleString('en')}` : ''); tip.append(a, c); const r = cv.getBoundingClientRect(), x = ev.clientX - r.left; tip.style.left = Math.min(x + 14, r.width - 250) + 'px'; tip.style.top = ev.clientY - r.top + 16 + 'px'; });
  cv.addEventListener('pointerleave', () => { tip.hidden = true; });
  cv.addEventListener('click', ev => { const k = near(ev); pick(k === picked ? null : k); });
  const bar = document.getElementById('wheel-heads');
  for (const [k, t] of head) { const b = document.createElement('button'); b.type = 'button'; b.dataset.wheel = k; b.textContent = t; b.setAttribute('aria-pressed', 'false'); b.onclick = () => pick(picked === k ? null : k); bar.append(b); }
  function fit() { size = cv.parentElement.clientWidth; dpr = Math.max(1, window.devicePixelRatio || 1); cv.width = size * dpr; cv.height = size * dpr; cv.style.width = cv.style.height = size + 'px'; ctx = cv.getContext('2d'); draw(); }
  window.addEventListener('resize', fit); (document.fonts ? document.fonts.ready : Promise.resolve()).then(() => { fit(); pick(null); });
})();
