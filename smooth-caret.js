// Obsidian Prism — FastDOM Smooth Typing Caret Engine
// Separates measure & mutate phases with zero forced layout reflow.

(function (G) {
  'use strict';
  if (!G) return;

  const BLOCK_RE = /^(P|DIV|BLOCKQUOTE|UL|OL|LI|PRE|H[1-6]|HR)$/i;
  const ZWSP_RE = /^[\u200b\ufeff]*$/;
  const A_CARET = 'data-ag-cs-smooth-caret';
  const A_HOST = 'data-ag-cs-caret-host';
  const A_VIS = 'data-ag-cs-caret-visible';
  const A_TYP = 'data-ag-cs-caret-typing';
  const S_CARET = '.ag-cs-smooth-caret';
  const S_PART = '.ag-cs-caret-particles';
  const MAX_PARTICLES = 72;
  const M = Math;
  const isFn = (v) => typeof v === 'function';
  const isNum = (v) => typeof v === 'number';
  const isEl = (n) => n?.nodeType === 1;
  const isTxt = (n) => n?.nodeType === 3;
  const isBr = (n) => n?.nodeName === 'BR';
  const getDoc = () => (typeof document < 'u' ? document : null);
  const rAF = (cb) => (typeof requestAnimationFrame === 'function' ? requestAnimationFrame(cb) : 0);
  const rectOf = (n) => (n && isFn(n.getBoundingClientRect) ? n.getBoundingClientRect() : null);
  const rectsOf = (n) => (n && isFn(n.getClientRects) ? n.getClientRects() : null);
  const rmAttr = (el, k) => { if (el?.hasAttribute?.(k)) el.removeAttribute(k); };
  const isBlockEl = (n) => !!(isEl(n) && BLOCK_RE.test(n.nodeName || n.tagName || ''));
  const isDecoEl = (n) => !!(isEl(n) && !isBr(n) && (n.getAttribute?.('contenteditable') === 'false' || n.hasAttribute?.('data-lexical-decorator')));
  const txtOf = (n) => n.data ?? n.nodeValue ?? '';
  const isBlankTxt = (n) => ZWSP_RE.test(txtOf(n));
  const noEdTxt = (ed) => !(ed.textContent && !ZWSP_RE.test(ed.textContent));
  const cnLen = (n, d = -1) => n?.childNodes?.length ?? d;
  const newWM = () => new WeakMap();
  const prevSib = (n) => {
    if (!n) return null;
    if (n.previousSibling !== undefined) return n.previousSibling;
    const kids = n.parentNode?.childNodes;
    if (!kids) return null;
    for (let i = kids.length; --i > 0;) if (kids[i] === n) return kids[i - 1];
    return null;
  };

  function snapDevicePx(value, dpr = 1) {
    const v = +value || 0, n = +dpr, d = n > 0 && isFinite(n) ? M.min(4, n) : 1;
    return +(M.round(v * d) / d).toFixed(3);
  }

  function createSmoothCaretController({ isDestroyed, isEnabled, isParticlesAllowed, setAttrIfChanged, runGuardedMut }) {
    let tm = null, raf = 0, blinkAt = 0;
    let pTyp = false, pRef = false, pScr = false, pendingBurst = '';
    let mEpoch = 1, sEpoch = 1, edList = [], scanAt = 0;
    let pCv = null, pCtx = null, pRaf = 0, pLastAt = 0, pW = 0, pH = 0, pDpr = 1, pVis = false;
    let palCache = null, palEpoch = -1, pCount = 0, lastCaretBox = null;
    const pPool = Array.from({ length: MAX_PARTICLES }, () => ({ x: 0, y: 0, vx: 0, vy: 0, floorY: 0, sz: 2, life: 0, maxLife: 0, rot: 0, vrot: 0, c: '#8AB4F8', del: 0, bounced: 0 }));
    const mCache = newWM(), prevSt = newWM(), cNode = newWM(), sigCache = newWM();
    let eCache = newWM();
    const isDead = () => isDestroyed() || !isEnabled();
    const canParticles = () => !isDead() && (!isFn(isParticlesAllowed) || !!isParticlesAllowed());
    const cAF = () => { if (raf && typeof cancelAnimationFrame === 'function') { cancelAnimationFrame(raf); raf = 0; } };
    const cpAF = () => { if (pRaf && typeof cancelAnimationFrame === 'function') { cancelAnimationFrame(pRaf); pRaf = 0; } };
    const setPVis = (on) => {
      if (!pCv || pVis === !!on) return;
      pVis = !!on;
      if (pCv.style) pCv.style.display = pVis ? 'block' : 'none';
    };

    function samplePalette(doc) {
      if (palCache && palEpoch === mEpoch) return palCache;
      palEpoch = mEpoch;
      const de = doc?.documentElement;
      const cs = de && isFn(getComputedStyle) ? getComputedStyle(de) : null;
      const pick = (k, fb) => { const v = cs?.getPropertyValue?.(k)?.trim(); return v || fb; };
      const prim = pick('--primary', '#669DF6'), acc = pick('--ag-cs-accent', prim);
      const cob = pick('--ag-prism-cobalt', prim), iris = pick('--ag-prism-iris', acc);
      const amb = pick('--ag-prism-amber', '#F2B84B'), cor = pick('--ag-prism-coral', amb);
      const fg = pick('--foreground', '#E2E8F0');
      return (palCache = { type: [prim, acc, cob, iris, fg], del: [cor, amb, acc, prim, fg] });
    }

    function ensureParticleCtx(doc) {
      const de = doc?.documentElement;
      if (!de || !isFn(doc.createElement)) return null;
      if (!pCv || pCv.parentNode !== de) {
        pCv = doc.querySelector?.(S_PART) || null;
        if (!pCv) {
          pCv = doc.createElement('canvas');
          pCv.className = S_PART.slice(1);
          pCv.setAttribute('aria-hidden', 'true');
          pCv.setAttribute('data-ag-no-i18n', '');
          pCv.style.cssText = 'position:fixed;inset:0;width:100vw;height:100vh;pointer-events:none;z-index:2147483640;display:none;';
          de.appendChild(pCv);
          pVis = false;
        }
        pCtx = isFn(pCv.getContext) ? pCv.getContext('2d', { alpha: true, desynchronized: true }) || pCv.getContext('2d') : null;
      }
      if (!pCtx) return null;
      const w = (typeof window < 'u' && window.innerWidth) || 0, h = (typeof window < 'u' && window.innerHeight) || 0;
      const dpr = M.min(2, M.max(1, (typeof window < 'u' && +window.devicePixelRatio) || 1));
      if (w > 0 && h > 0 && (pW !== w || pH !== h || pDpr !== dpr)) {
        pW = w; pH = h; pDpr = dpr;
        pCv.width = M.round(w * dpr); pCv.height = M.round(h * dpr);
      }
      return pW > 0 && pH > 0 ? pCtx : null;
    }

    function stepParticles(now) {
      pRaf = 0;
      const doc = getDoc();
      if (!canParticles() || !pCount || !doc) {
        pCount = 0;
        if (pCtx && pW > 0 && pH > 0) { pCtx.setTransform(1, 0, 0, 1, 0, 0); pCtx.clearRect(0, 0, pCv.width, pCv.height); }
        setPVis(false);
        return;
      }
      const ctx = ensureParticleCtx(doc);
      if (!ctx) { pCount = 0; return; }
      const dt = pLastAt ? M.min(0.036, M.max(0.004, (now - pLastAt) / 1000)) : 0.008;
      pLastAt = now;
      ctx.setTransform(pDpr, 0, 0, pDpr, 0, 0);
      ctx.clearRect(0, 0, pW, pH);
      let alive = 0;
      for (let i = 0; i < pCount; i++) {
        const pt = pPool[i];
        pt.life -= dt;
        if (pt.life <= 0) continue;
        const g = pt.del ? 640 : 520;
        pt.vy += g * dt;
        pt.vx *= pt.del ? 0.985 : 0.98;
        pt.x += pt.vx * dt;
        pt.y += pt.vy * dt;
        pt.rot += pt.vrot * dt;
        if (pt.y >= pt.floorY && pt.vy > 0) {
          pt.y = pt.floorY;
          pt.vy = -pt.vy * (pt.bounced ? 0.34 : pt.del ? 0.52 : 0.44);
          pt.vx *= 0.84;
          pt.bounced = 1;
        }
        const a = M.max(0, M.min(1, pt.life / pt.maxLife));
        const r = pt.sz * (0.45 + 0.55 * a);
        ctx.save();
        ctx.globalAlpha = a * (pt.del ? 0.94 : 0.82);
        ctx.fillStyle = pt.c;
        ctx.translate(pt.x, pt.y);
        ctx.rotate(pt.rot);
        ctx.fillRect(-r, -r, r * 2, r * 2);
        ctx.restore();
        if (alive !== i) {
          const tmp = pPool[alive];
          pPool[alive] = pt;
          pPool[i] = tmp;
        }
        alive++;
      }
      ctx.globalAlpha = 1;
      pCount = alive;
      if (pCount > 0) pRaf = rAF(stepParticles);
      else { pLastAt = 0; setPVis(false); }
    }

    function spawnBurst(doc, x, y, h, kind) {
      if (!canParticles() || !isFinite(x) || !isFinite(y)) return;
      if (!ensureParticleCtx(doc)) return;
      setPVis(true);
      const isDel = kind === 'delete';
      const pal = samplePalette(doc)[isDel ? 'del' : 'type'];
      const n = isDel ? 8 : 4;
      const baseY = y + M.max(8, h * 0.55), floorY = y + M.max(14, h) + 3;
      for (let i = 0; i < n; i++) {
        const slot = pCount < MAX_PARTICLES ? pPool[pCount++] : pPool[i % MAX_PARTICLES];
        const ang = (isDel ? -1.57 + (M.random() - 0.5) * 2.3 : -1.57 + (M.random() - 0.5) * 1.7);
        const spd = isDel ? 125 + M.random() * 145 : 75 + M.random() * 95;
        slot.x = x + (M.random() - 0.5) * (isDel ? 8 : 4);
        slot.y = baseY + (M.random() - 0.5) * 6;
        slot.vx = M.cos(ang) * spd;
        slot.vy = M.sin(ang) * spd - (isDel ? 32 : 12);
        slot.floorY = floorY;
        slot.sz = isDel ? 1.8 + M.random() * 1.9 : 1.4 + M.random() * 1.4;
        slot.maxLife = slot.life = isDel ? 0.34 + M.random() * 0.24 : 0.24 + M.random() * 0.16;
        slot.rot = M.random() * 6.28;
        slot.vrot = (M.random() - 0.5) * (isDel ? 14 : 9);
        slot.c = pal[(M.random() * pal.length) | 0];
        slot.del = isDel ? 1 : 0;
        slot.bounced = 0;
      }
      if (!pRaf) {
        pLastAt = 0;
        const nowTs = typeof performance < 'u' && isFn(performance.now) ? performance.now() : Date.now();
        stepParticles(nowTs);
      }
    }

    const isQuickEmpty = (ed, fn) => {
      const ch = ed.children, cns = ed.childNodes;
      if (!ch && !cns) return noEdTxt(ed);
      if (ch?.length > 1 || cns?.length > 1 || (isTxt(fn) && !isBlankTxt(fn))) return false;
      let cur = ch?.[0] || ed.firstChild || cns?.[0] || null;
      for (let d = 0; d < 3; d++) {
        if (!cur || isBr(cur)) return true;
        if (isTxt(cur)) return isBlankTxt(cur);
        if (isDecoEl(cur)) return false;
        const k = cur.childNodes;
        if (!k?.length) return d < 2;
        if (k.length > 1) return false;
        cur = k[0];
      }
      return false;
    };

    const hasContent = (ed) => {
      if (!ed.childNodes) return !noEdTxt(ed);
      const st = [ed];
      for (let seen = 0; st.length && seen < 64;) {
        const list = st.pop().childNodes;
        for (let i = list ? list.length : 0; i--;) {
          const ch = list[i];
          if (!ch) continue;
          if (++seen >= 64) return true;
          if (isTxt(ch)) { if (!isBlankTxt(ch)) return true; }
          else if (isEl(ch)) {
            if (isDecoEl(ch)) return true;
            if (ch.childNodes?.length) st.push(ch);
          }
        }
      }
      return false;
    };

    function teardown() {
      if (tm) { clearTimeout(tm); tm = null; }
      cAF();
      cpAF();
      blinkAt = scanAt = pCount = pLastAt = pW = pH = 0;
      pTyp = pRef = pScr = pVis = false; pendingBurst = '';
      pCv = pCtx = palCache = lastCaretBox = null;
      edList = [];
      const doc = getDoc();
      if (!doc) return;
      doc.querySelectorAll?.(S_CARET)?.forEach?.((n) => n.remove());
      doc.querySelectorAll?.(S_PART)?.forEach?.((n) => n.remove());
      for (const a of [A_CARET, A_HOST]) doc.querySelectorAll?.(`[${a}]`)?.forEach?.((n) => n.removeAttribute(a));
    }

    function bumpMetricsEpoch() { mEpoch += 1; scanAt = 0; eCache = newWM(); }
    function invalidateSelection() { sEpoch += 1; }

    function getMetrics(ed, force) {
      let rec = mCache.get(ed);
      if (rec && !force && rec[3] === mEpoch) return rec;
      const cs = isFn(getComputedStyle) ? getComputedStyle(ed) : null;
      const pf = (k, d) => parseFloat(cs?.[k]) || d;
      const fs = pf('fontSize', 14), gh = M.max(16, M.min(24, M.round(fs * 1.28)));
      const dh = M.max(16, M.min(28, pf('lineHeight', fs * 1.5)));
      rec = [pf('paddingLeft', 8), gh, pf('paddingTop', 8) + M.max(0, M.round((dh - gh) / 2)), mEpoch];
      mCache.set(ed, rec);
      return rec;
    }

    function measureBox(doc, ed, refresh, hasSel, range, isCol) {
      const edR = rectOf(ed), [padL, gh, emptyTop] = getMetrics(ed, refresh), NO_BOX = { collapsed: false };
      const mkBox = (left, top, height) => {
        if ((ed.scrollHeight || 0) > (ed.clientHeight || 0) + 2 && edR.height > 0 && (top < edR.top - 4 || top + height > edR.bottom + 6)) return NO_BOX;
        return { collapsed: true, left, top, height };
      };
      const mkR = (r, l) => mkBox(l ?? r.left, r.top, r.height);
      const saveProbe = (r) => {
        if (r && r.height > 0 && r.height < 36 && edR.height > 0) eCache.set(ed, [r.left - edR.left, r.top - edR.top, r.height, mEpoch]);
      };
      const okR = (r, rt) => !!(r && r.height > 0 && ((rt ? r.right : r.left) > 0 || r.top > 0));
      const rRect = (rg) => { const rs = rectsOf(rg); return rs?.length ? rs[rs.length - 1] : rectOf(rg); };
      const elRect = (el, deco) => {
        const ok = (r) => r && r.height > 0 && r.right > 0 && (deco || (isNum(r.width) ? r.width > 0 : !isNum(r.left) || r.right > r.left));
        const rs = rectsOf(el);
        if (rs) for (let i = rs.length; i--;) if (ok(rs[i])) return rs[i];
        const b = rectOf(el);
        return ok(b) ? b : null;
      };
      const boxAfter = (pr) => { const h = M.min(gh, pr.height || gh); return mkBox(pr.right, pr.top + M.max(0, (pr.height - h) / 2), h); };
      const inlineRight = (el, blk) => {
        if (!isEl(el) || isBr(el) || (!blk && isBlockEl(el))) return null;
        const pr = elRect(el, isDecoEl(el));
        return pr ? boxAfter(pr) : null;
      };
      let prevRect = null;
      const findPrev = (start, inc) => {
        prevRect = null;
        if (!inc && (!start || start === ed || isBlockEl(start))) return null;
        for (let cur = start, chk = inc, s = 0; cur && cur !== ed && s < 24; s++) {
          if (chk) {
            chk = 0;
            if (isTxt(cur)) { if (!isBlankTxt(cur)) return cur; }
            else if (isEl(cur)) {
              if (isBr(cur) || isBlockEl(cur)) return null;
              const d = isDecoEl(cur);
              if ((prevRect = elRect(cur, d))) return cur;
              if (d) return null;
            }
          }
          const pv = prevSib(cur);
          if (pv) { cur = pv; chk = 1; continue; }
          const p = cur.parentNode;
          if (!p || p === ed || isBlockEl(p)) return null;
          cur = p;
        }
        return null;
      };
      const prevEnd = (start, inc) => {
        const n = findPrev(start, inc);
        if (!n) return null;
        if (isEl(n)) return boxAfter(prevRect);
        if (isTxt(n) && isFn(doc.createRange)) {
          const str = txtOf(n);
          let end = str.length;
          while (end && ZWSP_RE.test(str[end - 1])) end--;
          if (!end) return null;
          try {
            const tr = doc.createRange();
            const tryAt = (st, rt) => { tr.setStart(n, st); tr.setEnd(n, end); const r = rRect(tr); return okR(r, rt) ? mkR(r, rt ? r.right : r.left) : null; };
            return tryAt(end) || tryAt(end - 1, 1);
          } catch {}
        }
        return null;
      };

      if (hasSel) {
        if (!isCol) return NO_BOX;
        if (range && ed.contains?.(range.startContainer)) {
          const sc = range.startContainer, so = range.startOffset, scIsEl = isEl(sc), scn = scIsEl ? sc.childNodes : null;
          // Guard 1 & 2: 芯片内部对齐右侧；元素级光标紧邻内联芯片/元素后先于 getClientRects() 对齐右侧
          const chip = (scIsEl ? sc : sc?.parentElement || sc?.parentNode)?.closest?.('[contenteditable="false"],[data-lexical-decorator]');
          let box = chip && chip !== ed && ed.contains(chip) ? inlineRight(chip, 1) : scn && so > 0 ? inlineRight(scn[so - 1]) : null;
          if (box) return box;
          // Guard 3: 文本/ZWSP offset===0 或空白文本的假矩形交叉校验
          const r0 = rRect(range);
          if (okR(r0)) {
            if (!so || (isTxt(sc) && isBlankTxt(sc))) {
              const pv = findPrev(sc);
              if (isEl(pv) && prevRect && M.abs(r0.top - prevRect.top) < M.max(gh, prevRect.height) && r0.left < prevRect.right - 2) {
                return mkR(r0, prevRect.right + 1);
              }
            }
            return mkR(r0);
          }
          const brBox = (n, sgl) => {
            const r = isBr(n) ? rectOf(n) : null;
            if (!okR(r)) return null;
            if ((!sgl || scn?.length <= 1) && isQuickEmpty(ed, sc)) saveProbe(r);
            return mkR(r);
          };
          if ((box = brBox(sc) || (scIsEl && brBox(scn?.[so], 1)))) return box;
          const cp = scIsEl && so > 0 ? scn?.[so - 1] : null, br = isBr(cp) ? rectOf(cp) : null;
          if (okR(br)) {
            const mg = cp.hasAttribute?.('data-lexical-managed-linebreak') || scn?.length === 1;
            const sr = rectOf(sc), left = sr?.left > 0 ? sr.left : br.left, top = mg ? br.top : br.bottom;
            if (mg && scn?.length <= 1 && isQuickEmpty(ed, sc)) saveProbe({ left, top, height: br.height });
            return mkBox(left, top, br.height);
          }
          // Guard 4: 元素边界/空内联 span/ZWSP 前驱（折行芯片或普通文本）测距
          if ((box = cp ? prevEnd(cp, 1) : (scIsEl && !so) || (isTxt(sc) && isBlankTxt(sc)) ? prevEnd(sc) : null)) return box;
          if (scIsEl && sc !== ed && !so) {
            const sr = rectOf(sc);
            if (sr && (sr.left > 0 || sr.top > 0)) return mkBox(sr.left, sr.top, M.min(gh, sr.height || gh));
          }
        }
      }

      if (hasContent(ed)) return NO_BOX;
      const cached = eCache.get(ed);
      return cached && cached[3] === mEpoch ? mkBox(edR.left + cached[0], edR.top + cached[1], cached[2]) : mkBox(edR.left + padL, edR.top + emptyTop, gh);
    }

    function resolveEditors(doc, ae, refresh) {
      const now = Date.now();
      if (!refresh && edList.length && now - scanAt < 1200 && edList.every((e) => e && e.isConnected !== false) && (!(ae?.isContentEditable || ae?.getAttribute?.('contenteditable') === 'true') || edList.includes(ae))) return edList;
      edList = [...doc.querySelectorAll('[data-testid="agent-input-box"] [contenteditable="true"]')];
      scanAt = now;
      return edList;
    }

    function measureSnapshot(refresh, checkScroll = true) {
      const doc = getDoc();
      if (isDead() || !doc) return null;
      const ae = doc.activeElement, editors = resolveEditors(doc, ae, refresh);
      if (!editors.length) return null;
      const sel = isFn(doc.getSelection) ? doc.getSelection() : null, list = [];
      for (const ed of editors) {
        const host = ed.parentElement;
        if (!host) continue;
        const focused = ae === ed || !!(ae && ed.contains?.(ae));
        if (!focused) {
          sigCache.delete(ed);
          const cc = cNode.get(host);
          const vis = cc && cc.isConnected !== false ? cc.getAttribute?.(A_VIS) === '1' : !!host.querySelector?.(`${S_CARET}[${A_VIS}="1"]`);
          if (!host.hasAttribute?.(A_HOST) || ed.hasAttribute?.(A_CARET) || vis) list.push([ed, host]);
          continue;
        }
        let scrolledOnly = false;
        const rc = sel?.rangeCount || 0;
        const r0 = rc && isFn(sel.getRangeAt) ? sel.getRangeAt(0) : null;
        const col = r0?.collapsed ?? (rc ? !!sel.isCollapsed : true);
        const fn = r0?.endContainer ?? (rc ? sel.focusNode : null);
        const fo = isNum(r0?.endOffset) ? r0.endOffset : rc ? sel.focusOffset : -1;
        const cc = ed.children?.length ?? cnLen(ed, 0);
        const fp = fn && fn !== ed ? fn.parentNode : null, gp = fp && fp !== ed ? fp.parentNode : null;
        const lLen = typeof fn?.nodeValue === 'string' ? fn.nodeValue.length : cnLen(fn, cc);
        const pn = fn && fn !== ed ? (isEl(fn) && fo > 0 ? fn.childNodes?.[fo - 1] || null : prevSib(fn) || (fp && !isBlockEl(fp) ? prevSib(fp) : null)) : null;
        const pk = pn && pn !== ed && !isTxt(pn) ? cnLen(pn, 0) : 0;
        const pSig = !pn || pn === ed ? -1 : isTxt(pn) ? txtOf(pn).length : `${pk}:${!isBlockEl(pn) && (isDecoEl(pn) || pk <= 8) && typeof pn.textContent === 'string' ? pn.textContent.length : 0}`;
        const sigStr = [mEpoch, sEpoch, rc, col ? 1 : 0, fo, cc, lLen, cnLen(fp), cnLen(gp), pSig].join(':');
        const prev = sigCache.get(ed);
        const same = !refresh && !!prev && (ed.hasAttribute?.(A_CARET) || prev[4]) && prev[0] === sigStr && prev[1] === fn && prev[2] === pn;
        if (same && !checkScroll) continue;
        const hsl = host.scrollLeft || 0, hst = host.scrollTop || 0;
        const scKey = `${ed.scrollLeft || 0},${ed.scrollTop || 0},${hsl},${hst}`;
        if (same) {
          if (prev[3] === scKey) continue;
          scrolledOnly = true;
        }
        const measured = measureBox(doc, ed, refresh, rc > 0, r0, col);
        const hostRect = measured?.collapsed ? rectOf(host) : null;
        sigCache.set(ed, [sigStr, fn, pn, scKey, !(measured?.collapsed && hostRect)]);
        list.push([ed, host, focused, measured, hostRect, host.clientLeft || 0, host.clientTop || 0, hsl, hst, isQuickEmpty(ed, fn), scrolledOnly]);
      }
      return list;
    }

    function applyMutations(snapList, isTyping, burstKind = '') {
      if (isDead()) { teardown(); return; }
      const doc = getDoc();
      if (!snapList?.length || !doc) return;
      let burstAnchor = null;
      runGuardedMut(() => {
        const dpr = (typeof window < 'u' && +window.devicePixelRatio) || 1;
        for (const [ed, host, focused, measured, hostRect, cl, ct, sl, st, empty, scrolledOnly] of snapList) {
          setAttrIfChanged(host, A_HOST, '1');
          let caret = cNode.get(host);
          if (!caret || caret.parentElement !== host) caret = host.querySelector(S_CARET);
          if (!caret) {
            caret = doc.createElement('div');
            caret.className = S_CARET.slice(1);
            caret.setAttribute('aria-hidden', 'true');
            caret.setAttribute('data-ag-no-i18n', '');
            host.appendChild(caret);
          }
          cNode.set(host, caret);
          if (!focused || !measured?.collapsed || !hostRect) { rmAttr(caret, A_VIS); rmAttr(ed, A_CARET); continue; }
          lastCaretBox = [measured.left, measured.top, measured.height || 18];
          if (burstKind) burstAnchor = lastCaretBox;

          const x = snapDevicePx(measured.left - hostRect.left - cl + sl, dpr);
          const y = snapDevicePx(measured.top - hostRect.top - ct + st, dpr);
          const h = M.max(15, snapDevicePx(measured.height || 18, dpr));
          const prev = prevSt.get(caret), cs = caret.style, tr = `translate3d(${x}px, ${y}px, 0)`, hs = `${h}px`;
          const moved = !prev || prev[0] !== x || prev[1] !== y;

          if (caret.getAttribute(A_VIS) !== '1' || (prev && !prev[3] && empty) || scrolledOnly) {
            cs.transition = 'none'; cs.transform = tr; cs.height = hs;
            if (!rAF(() => { if (caret.isConnected) cs.transition = ''; })) cs.transition = '';
          } else {
            if (moved) cs.transform = tr;
            if (!prev || prev[2] !== h) cs.height = hs;
          }
          prevSt.set(caret, [x, y, h, empty]);
          setAttrIfChanged(caret, A_VIS, '1');
          setAttrIfChanged(ed, A_CARET, '1');
          const now = Date.now(), ms = isTyping ? 420 : prev && moved && now - blinkAt >= 60 ? 220 : 0;
          if (ms) {
            blinkAt = now;
            setAttrIfChanged(caret, A_TYP, '1');
            if (tm) clearTimeout(tm);
            tm = setTimeout(() => { tm = null; if (caret.isConnected) caret.removeAttribute(A_TYP); }, ms);
          }
        }
      });
      const anchor = burstAnchor || lastCaretBox;
      if (anchor && burstKind) spawnBurst(doc, anchor[0], anchor[1], anchor[2], burstKind);
    }

    function sync(isTyping, refresh, checkScroll = true, burstKind = '') {
      if (isDead()) { teardown(); return; }
      const snapList = measureSnapshot(refresh, checkScroll);
      if (snapList?.length) applyMutations(snapList, isTyping, burstKind);
      else if (burstKind && lastCaretBox) {
        const doc = getDoc();
        if (doc) spawnBurst(doc, lastCaretBox[0], lastCaretBox[1], lastCaretBox[2], burstKind);
      }
    }

    function queue(isTyping, immediate, refresh, isScroll, burstKind = '') {
      if (isDead()) return;
      pTyp ||= !!isTyping; pRef ||= !!refresh; pScr ||= !!isScroll;
      if (burstKind === 'delete' || (!pendingBurst && burstKind)) pendingBurst = burstKind;
      const run = () => { raf = 0; const t = pTyp, r = pRef, s = pScr, b = pendingBurst; pTyp = pRef = pScr = false; pendingBurst = ''; sync(t, r, s, b); };
      if (immediate) { cAF(); run(); }
      else if (!raf) { raf = rAF(run) || 0; if (!raf) run(); }
    }

    return { teardown, bumpMetricsEpoch, invalidateSelection, measureSnapshot, applyMutations, sync, queue };
  }

  const api = { createSmoothCaretController, snapDevicePx };
  if (typeof module === 'object' && module.exports) module.exports = api;
  G.__agPrismSmoothCaret = api;
})(typeof globalThis < 'u' ? globalThis : window);
