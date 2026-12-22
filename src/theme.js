const Theme = (() => {
  const COLOR_VARS = {
    bg_canvas: '--bg-canvas',
    bg_surface: '--bg-surface',
    bg_surface_elevated: '--bg-surface-elevated',
    bg_code: '--bg-code',
    accent_solid: '--accent-solid',
    accent_contrast: '--accent-contrast',
    border_subtle: '--border-subtle',
    cap_images: '--cap-images',
    cap_files: '--cap-files',
    cap_video: '--cap-video',
    cap_audio: '--cap-audio',
    cap_reasoning: '--cap-reasoning',
    cap_web_search: '--cap-web-search',
    text_primary: '--text-primary',
    text_secondary: '--text-secondary',
    text_muted: '--text-muted',
  };
  let current = null;
  let switchTimer = null;
  const systemLight = window.matchMedia
    ? window.matchMedia('(prefers-color-scheme: light)')
    : null;

  function systemScheme() {
    return systemLight && systemLight.matches ? 'light' : 'dark';
  }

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

  function apply(theme) {
    if (!theme) return;
    current = theme;
    const root = document.documentElement;
    const colors = theme.colors || {};
    for (const [key, cssVar] of Object.entries(COLOR_VARS)) {
      if (typeof colors[key] === 'string') root.style.setProperty(cssVar, colors[key]);
    }
    const accentRgb = parseHex(colors.accent_solid);
    if (accentRgb) {
      root.style.setProperty(
        '--accent-glow',
        `rgba(${accentRgb.r}, ${accentRgb.g}, ${accentRgb.b}, 0.25)`,
      );
    }
    const canvasRgb = parseHex(colors.bg_canvas);
    if (canvasRgb) {
      const luminance = (0.2126 * canvasRgb.r + 0.7152 * canvasRgb.g + 0.0722 * canvasRgb.b) / 255;
      const scheme = luminance > 0.5 ? 'light' : 'dark';
      const previousScheme = root.dataset.scheme;
      root.style.colorScheme = scheme;
      root.dataset.scheme = scheme;
      if (previousScheme && previousScheme !== scheme) {
        root.classList.add('theme-switching');
        clearTimeout(switchTimer);
        switchTimer = setTimeout(() => root.classList.remove('theme-switching'), 340);
      }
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
    const theme = await window.__TAURI__.core.invoke('get_theme', { scheme: systemScheme() });
    apply(theme);
    return theme;
  }

  if (systemLight && typeof systemLight.addEventListener === 'function') {
    systemLight.addEventListener('change', () => {
      load().catch(() => {});
    });
  }

  return {
    load,
    apply,
    systemScheme,
    get current() {
      return current;
    },
  };
})();
