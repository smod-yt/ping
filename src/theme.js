const Theme = (() => {
  const COLOR_VARS = {
    bg_canvas: '--bg-canvas',
    bg_surface: '--bg-surface',
    bg_surface_elevated: '--bg-surface-elevated',
    bg_code: '--bg-code',
    accent_solid: '--accent-solid',
    border_subtle: '--border-subtle',
    text_primary: '--text-primary',
    text_secondary: '--text-secondary',
    text_muted: '--text-muted',
  };
  let current = null;

  function parseHex(input) {
    if (typeof input !== 'string') return null;
    let hex = input.trim().replace(/^#/, '');
    if (!/^[0-9a-f]+$/i.test(hex)) return null;
    if (hex.length === 3 || hex.length === 4) {
      hex = hex
        .split('')
        .map((c) => c + c)
        .join('');
    }
    if (hex.length !== 6 && hex.length !== 8) return null;
    return {
      r: parseInt(hex.slice(0, 2), 16),
      g: parseInt(hex.slice(2, 4), 16),
      b: parseInt(hex.slice(4, 6), 16),
    };
  }

  function relativeLuminance(c) {
    const channel = (v) => {
      const s = v / 255;
      return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
    };
    return 0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b);
  }

  function contrastRatio(a, b) {
    const la = relativeLuminance(a);
    const lb = relativeLuminance(b);
    return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
  }

  function apply(theme) {
    if (!theme) return;
    current = theme;
    const root = document.documentElement;
    const colors = theme.colors || {};
    for (const [key, cssVar] of Object.entries(COLOR_VARS)) {
      if (typeof colors[key] === 'string') root.style.setProperty(cssVar, colors[key]);
    }
    if (typeof colors.accent_solid === 'string' && typeof colors.accent_end === 'string') {
      root.style.setProperty(
        '--accent-gradient',
        `linear-gradient(180deg, ${colors.accent_solid} 0%, ${colors.accent_end} 100%)`,
      );
    }
    const accentRgb = parseHex(colors.accent_solid);
    if (accentRgb) {
      root.style.setProperty(
        '--accent-glow',
        `rgba(${accentRgb.r}, ${accentRgb.g}, ${accentRgb.b}, 0.25)`,
      );
      const accentEndRgb = parseHex(colors.accent_end) || accentRgb;
      const white = { r: 255, g: 255, b: 255 };
      const whiteContrast = Math.min(
        contrastRatio(white, accentRgb),
        contrastRatio(white, accentEndRgb),
      );
      root.style.setProperty('--accent-contrast', whiteContrast >= 3 ? '#ffffff' : '#0d0c0b');
    }
    const canvasRgb = parseHex(colors.bg_canvas);
    if (canvasRgb) {
      const luminance = (0.2126 * canvasRgb.r + 0.7152 * canvasRgb.g + 0.0722 * canvasRgb.b) / 255;
      const scheme = luminance > 0.5 ? 'light' : 'dark';
      root.style.colorScheme = scheme;
      root.dataset.scheme = scheme;
    }
    const fonts = theme.fonts || {};
    if (typeof fonts.ui === 'string') root.style.setProperty('--font-ui', fonts.ui);
    if (typeof fonts.code === 'string') root.style.setProperty('--font-code', fonts.code);
    if (Number.isFinite(fonts.ui_size)) {
      root.style.setProperty('--ui-scale', String(fonts.ui_size / 15));
    }
    if (Number.isFinite(fonts.code_size)) {
      root.style.setProperty('--code-scale', String(fonts.code_size / 13));
    }
    const spacing = theme.spacing || {};
    const px = (value) => (Number.isFinite(value) ? `${value}px` : null);
    const spacingVars = {
      content_padding_x: '--space-content-x',
      content_padding_y: '--space-content-y',
      content_gap: '--space-content-gap',
      bar_padding_x: '--space-bar-x',
      bar_padding_y: '--space-bar-y',
    };
    for (const [key, cssVar] of Object.entries(spacingVars)) {
      const value = px(spacing[key]);
      if (value) root.style.setProperty(cssVar, value);
    }
  }

  async function load() {
    const theme = await window.__TAURI__.core.invoke('get_theme');
    apply(theme);
    return theme;
  }

  return {
    load,
    apply,
    get current() {
      return current;
    },
  };
})();
