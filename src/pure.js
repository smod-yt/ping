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
    formatContextBlock,
    formatContextTooltip,
    screenshotHotkeyPlan,
  };
});
