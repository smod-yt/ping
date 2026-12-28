const Motion = (() => {
  const LEVELS = ['off', 'minimal', 'balanced', 'max'];
  const MIN_LEVEL = { controls: 1, geometry: 2, stream: 2, effects: 2, collapse: 1 };
  let state = normalize();
  let bound = false;

  function normalize(raw) {
    const value = raw && typeof raw === 'object' ? raw : {};
    let level = value.level;
    if (typeof level === 'string') {
      const index = LEVELS.indexOf(level);
      level = index >= 0 ? index : 2;
    }
    level = Number(level);
    if (!Number.isFinite(level)) level = 2;
    level = Math.min(3, Math.max(0, Math.round(level)));
    return {
      level,
      geometry: value.geometry !== false,
      stream: value.stream !== false,
      controls: value.controls !== false,
      effects: value.effects !== false,
      collapse: value.collapse !== false,
    };
  }

  function reducedOS() {
    return Boolean(
      window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches,
    );
  }

  function apply(raw) {
    state = normalize(raw);
    const root = document.documentElement;
    root.dataset.motion = LEVELS[state.level];
    root.dataset.motionGeometry = state.geometry ? 'on' : 'off';
    root.dataset.motionStream = state.stream ? 'on' : 'off';
    root.dataset.motionControls = state.controls ? 'on' : 'off';
    root.dataset.motionEffects = state.effects ? 'on' : 'off';
    root.dataset.motionCollapse = state.collapse ? 'on' : 'off';
    return { ...state };
  }

  function bind() {
    if (bound || !window.__TAURI__ || !window.__TAURI__.event) return;
    bound = true;
    window.__TAURI__.event.listen('ping:animations', (event) => apply(event.payload)).catch(() => {});
  }

  async function load() {
    bind();
    const data = await window.__TAURI__.core.invoke('get_animations');
    return apply(data);
  }

  function allows(feature, minLevel = null) {
    if (reducedOS() || state.level === 0) return false;
    const min = minLevel == null ? MIN_LEVEL[feature] || 1 : minLevel;
    if (state.level < min) return false;
    if (feature === 'geometry') return state.geometry;
    if (feature === 'stream') return state.stream;
    if (feature === 'controls') return state.controls;
    if (feature === 'effects') return state.effects;
    if (feature === 'collapse') return state.collapse;
    return true;
  }

  function maxOnly(feature = 'controls') {
    return state.level >= 3 && allows(feature, 3);
  }

  function clearReveal(el) {
    if (!el || !el._revealAnim) return;
    const anim = el._revealAnim;
    el._revealAnim = null;
    try {
      anim.cancel();
    } catch {}
    el.style.height = '';
    el.style.overflow = '';
  }

  // Smoothly shows or hides a block that uses the hidden attribute.
  function reveal(el, open, opts = {}) {
    if (!el) return;
    open = Boolean(open);
    if (el._revealOpen === open) return;
    if (el._revealAnim) clearReveal(el);
    el._revealOpen = open;
    const feature = opts.feature || 'controls';
    const minLevel = opts.minLevel == null ? 2 : opts.minLevel;
    const fancy = state.level >= 3;
    const fade = opts.fade !== false;
    const canAnimate = allows(feature, minLevel) && typeof el.animate === 'function';
    if (open) {
      if (!el.hidden) return;
      el.hidden = false;
      if (!canAnimate) return;
      const height = el.scrollHeight;
      if (!height) return;
      const ms = opts.duration || (fancy ? 220 : 160);
      el.style.overflow = 'hidden';
      el.style.height = '0px';
      const frames = fade
        ? [
            { height: '0px', opacity: 0 },
            { height: `${height}px`, opacity: 1 },
          ]
        : [{ height: '0px' }, { height: `${height}px` }];
      const anim = el.animate(frames, {
        duration: ms,
        easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
      });
      el._revealAnim = anim;
      anim.onfinish = () => {
        if (el._revealAnim !== anim) return;
        el._revealAnim = null;
        el.style.height = '';
        el.style.overflow = '';
      };
    } else {
      if (el.hidden) return;
      if (!canAnimate) {
        el.hidden = true;
        return;
      }
      const height = el.getBoundingClientRect().height || el.scrollHeight;
      if (!height) {
        el.hidden = true;
        return;
      }
      const ms = opts.duration || (fancy ? 180 : 120);
      el.style.overflow = 'hidden';
      const frames = fade
        ? [
            { height: `${height}px`, opacity: 1 },
            { height: '0px', opacity: 0 },
          ]
        : [{ height: `${height}px` }, { height: '0px' }];
      const anim = el.animate(frames, {
        duration: ms,
        easing: 'cubic-bezier(0.4, 0, 1, 1)',
      });
      el._revealAnim = anim;
      anim.onfinish = () => {
        if (el._revealAnim !== anim) return;
        el._revealAnim = null;
        el.hidden = true;
        el.style.height = '';
        el.style.overflow = '';
      };
    }
  }

  apply(state);

  return {
    get state() {
      return { ...state };
    },
    apply,
    load,
    allows,
    maxOnly,
    reveal,
    reducedOS,
  };
})();
