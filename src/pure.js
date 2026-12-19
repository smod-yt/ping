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

  return { evaluateExpression, parseHeadersText, linkCitations };
});
