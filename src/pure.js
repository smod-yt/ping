// Pure helpers shared by the app windows and the Node unit tests.
(function (root, factory) {
  const api = factory();
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.PingPure = api;
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  // Minimal recursive-descent arithmetic evaluator (no eval): + - * / % ^ ** × ÷, parentheses.
  function evaluateExpression(src) {
    const s = src.replace(/×/g, '*').replace(/÷/g, '/');
    let i = 0;
    const fail = () => {
      throw new Error('invalid expression');
    };
    const skip = () => {
      while (i < s.length && /\s/.test(s[i])) i++;
    };
    function primary() {
      skip();
      if (s[i] === '(') {
        i++;
        const v = expr();
        skip();
        if (s[i] !== ')') fail();
        i++;
        return v;
      }
      const m = /^(?:\d+(?:[.,]\d*)?|[.,]\d+)/.exec(s.slice(i));
      if (!m) fail();
      i += m[0].length;
      return Number(m[0].replace(',', '.'));
    }
    function power() {
      const base = primary();
      skip();
      if (s[i] === '^' || (s[i] === '*' && s[i + 1] === '*')) {
        i += s[i] === '^' ? 1 : 2;
        return Math.pow(base, unary());
      }
      return base;
    }
    function unary() {
      skip();
      if (s[i] === '+') {
        i++;
        return unary();
      }
      if (s[i] === '-') {
        i++;
        return -unary();
      }
      return power();
    }
    function term() {
      let v = unary();
      for (;;) {
        skip();
        const c = s[i];
        if (c === '*' || c === '/' || c === '%') {
          i++;
          const r = unary();
          v = c === '*' ? v * r : c === '/' ? v / r : v % r;
        } else return v;
      }
    }
    function expr() {
      let v = term();
      for (;;) {
        skip();
        const c = s[i];
        if (c === '+') {
          i++;
          v += term();
        } else if (c === '-') {
          i++;
          v -= term();
        } else return v;
      }
    }
    try {
      const v = expr();
      skip();
      if (i !== s.length || !Number.isFinite(v)) return null;
      const rounded = Number(v.toPrecision(12));
      const str = String(Object.is(rounded, -0) ? 0 : rounded);
      return src.includes(',') ? str.replace('.', ',') : str;
    } catch {
      return null;
    }
  }

  function parseHeadersText(text) {
    const out = {};
    for (const raw of String(text || '').split(/\r?\n/)) {
      const line = raw.trim();
      if (!line) continue;
      const idx = line.indexOf(':');
      if (idx <= 0) return { ok: false, line };
      const name = line.slice(0, idx).trim();
      const value = line.slice(idx + 1).trim();
      if (!name || /\s/.test(name)) return { ok: false, line };
      out[name] = value;
    }
    return { ok: true, value: out };
  }

  // Turns [n] citation markers into clickable links pointing at the collected sources.
  function linkCitations(src, sources) {
    if (!sources || !sources.length) return src;
    let inFence = false;
    return src
      .split('\n')
      .map((line) => {
        if (/^(```|~~~)/.test(line.trimStart())) {
          inFence = !inFence;
          return line;
        }
        if (inFence) return line;
        return line
          .split(/(`+[^`]*`+)/g)
          .map((part) => {
            if (!part || part.startsWith('`')) return part;
            return part.replace(/\[(\d{1,2})\](?!\(|:)/g, (match, num, offset, str) => {
              const source = sources[Number(num) - 1];
              if (!source) return match;
              if (offset > 0 && str[offset - 1] === '!') return match;
              const url = source.url.replace(/[()\s]/g, (c) =>
                c === '(' ? '%28' : c === ')' ? '%29' : '%20',
              );
              return `[${num}](${url})`;
            });
          })
          .join('');
      })
      .join('\n');
  }

  // Finds which collected source a rendered link points to.
  function sourceIndexForHref(href, resolvedHref, sources) {
    if (!Array.isArray(sources) || !sources.length) return -1;
    let decoded = href;
    try {
      decoded = decodeURIComponent(href);
    } catch {}
    const candidates = [href, decoded, resolvedHref].filter(Boolean);
    const normalize = (url) => {
      try {
        return new URL(url).href;
      } catch {
        return url;
      }
    };
    for (let i = 0; i < sources.length; i++) {
      const url = String(sources[i]?.url || '');
      if (url && (candidates.includes(url) || candidates.includes(normalize(url)))) return i;
    }
    return -1;
  }

  // Builds the automatic-context block prepended to the user's message; empty when there is no context.
  function formatContextBlock(ctx, labels) {
    const selected = String(ctx?.selectedText || '').trim();
    const title = String(ctx?.windowTitle || '').trim();
    const processName = String(ctx?.processName || '').trim();
    const lines = [];
    if (selected) lines.push(labels.selected.replace('{text}', selected));
    if (title || processName) {
      lines.push(labels.activeWindow);
      if (title) lines.push(labels.windowTitle.replace('{title}', title));
      if (processName) lines.push(labels.processName.replace('{name}', processName));
    }
    if (!lines.length) return '';
    return [labels.header, ...lines].join('\n');
  }

  // Builds the hover tooltip for a selected-text or active-window context chip; long values are clipped.
  function formatContextTooltip(att, labels, maxLength = 150) {
    const clip = (value) => {
      const clean = String(value || '').replace(/\s+/g, ' ').trim();
      const chars = Array.from(clean);
      if (chars.length <= maxLength) return clean;
      return `${chars.slice(0, maxLength - 1).join('').trimEnd()}…`;
    };
    if (att?.contextType === 'selected') {
      const text = clip(att.text);
      return text ? labels.selected.replace('{text}', text) : labels.selectedLabel;
    }
    const lines = [labels.activeWindow];
    const title = clip(att?.windowTitle);
    const processName = clip(att?.processName);
    if (title) lines.push(labels.windowTitle.replace('{title}', title));
    if (processName) lines.push(labels.processName.replace('{name}', processName));
    return lines.join('\n');
  }

  // Length of streamed text that can be rendered now: complete lines, or a finished sentence in the open line.
  function streamCommitEnd(text, final = false) {
    const value = String(text || '');
    if (!value) return 0;
    if (final) return value.length;
    const lastNl = value.lastIndexOf('\n');
    const lineStart = lastNl + 1;
    const line = value.slice(lineStart);
    let fence = false;
    for (const row of value.slice(0, lineStart).split('\n')) {
      if (/^\s*(```|~~~)/.test(row)) fence = !fence;
    }
    let end;
    if (!line) {
      end = value.length;
    } else if (fence || /^\s*\|/.test(line)) {
      // Stay on whole rows inside code fences and tables; the next newline releases them.
      end = lineStart;
    } else {
      const sentence = /[.!?…](?:["'»”)\]]*)\s+/g;
      const space = line.length >= 180 ? line.lastIndexOf(' ') : -1;
      let match;
      while ((match = sentence.exec(line))) {
        // "1. " is a list marker, not the end of a sentence.
        if (match[0].startsWith('.') && /^\s*\d+$/.test(line.slice(0, match.index))) continue;
        end = lineStart + match.index + match[0].length;
      }
      if (!end && space > 0) end = lineStart + space + 1;
      if (!end) end = lineStart;
    }
    // A lone trailing "| ... |" row is only a table header once the "| --- |" row arrives.
    if (!fence) {
      const prefix = value.slice(0, end);
      const rows = prefix.split('\n');
      const lastIdx = prefix.endsWith('\n') ? rows.length - 2 : rows.length - 1;
      if (lastIdx >= 0) {
        const last = rows[lastIdx];
        const prev = lastIdx > 0 ? rows[lastIdx - 1] : '';
        const isRow = (row) => /^\s*\|/.test(row);
        const isSep = (row) => /\|/.test(row) && /^\s*\|?[\s:|-]+\|?\s*$/.test(row) && /-/.test(row);
        if (isRow(last) && !isSep(last) && !isRow(prev)) {
          let start = 0;
          for (let i = 0; i < lastIdx; i++) start += rows[i].length + 1;
          return start;
        }
      }
    }
    return end;
  }

  // Advances already-committable streamed text in bounded slices so a burst
  // (e.g. a whole list arriving in one chunk) renders over successive frames.
  function streamCommitStep(text, from, target) {
    const value = String(text || '');
    const start = Math.max(0, Math.min(value.length, Math.floor(Number(from) || 0)));
    const end = Math.max(start, Math.min(value.length, Math.floor(Number(target) || 0)));
    if (end <= start) return start;
    const rest = value.slice(start, end);
    const limit = 120;
    const nl = rest.indexOf('\n');
    // Keep table rows whole; splitting them would briefly render a broken row.
    if (/^\s*\|/.test(rest)) return start + (nl >= 0 ? nl + 1 : rest.length);
    if (nl >= 0 && nl + 1 <= limit) return start + nl + 1;
    const head = rest.slice(0, Math.min(rest.length, nl >= 0 ? nl + 1 : limit));
    const probe = head.slice(0, limit);
    const sentence = /[.!?…](?:["'»”)\]]*)\s+/g;
    let cut = 0;
    let match;
    while ((match = sentence.exec(probe))) {
      if (match[0].startsWith('.') && /^\s*\d+$/.test(probe.slice(0, match.index))) continue;
      cut = match.index + match[0].length;
    }
    if (!cut) cut = probe.lastIndexOf(' ') + 1;
    if (cut <= 0) cut = Math.min(limit, rest.length);
    return start + cut;
  }

  // Decides how a screenshot hotkey should update the pending screenshot attachment(s).
  function screenshotHotkeyPlan(attachments, action) {
    const hasScreenshot = attachments.some((att) => att && att.isScreenshot);
    if (action === 'replace' && hasScreenshot) return { remove: true, add: true };
    if (action === 'remove') return { remove: hasScreenshot, add: !hasScreenshot };
    return { remove: false, add: true };
  }

  return {
    evaluateExpression,
    parseHeadersText,
    linkCitations,
    sourceIndexForHref,
    formatContextBlock,
    formatContextTooltip,
    streamCommitEnd,
    streamCommitStep,
    screenshotHotkeyPlan,
  };
});
