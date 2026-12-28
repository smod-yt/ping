const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

const btn = document.getElementById('bubble-btn');
let bubbleAnim = null;

function applyLanguage() {
  const label = I18n.t('bubble.expand');
  btn.title = label;
  btn.setAttribute('aria-label', label);
}

async function refreshSettings() {
  try {
    await Theme.load();
  } catch {}
  try {
    await Motion.load();
  } catch {}
  try {
    await I18n.load();
    I18n.apply();
    applyLanguage();
  } catch {}
}

function stopBubbleAnim() {
  if (!bubbleAnim) return;
  const anim = bubbleAnim;
  bubbleAnim = null;
  try {
    anim.cancel();
  } catch {}
}

listen('ping:settings', refreshSettings).catch(() => {});

listen('ping:bubble_in', () => {
  stopBubbleAnim();
  if (!Motion.allows('collapse', 1) || typeof btn.animate !== 'function') return;
  const minimal = Motion.state.level <= 1;
  const frames = minimal
    ? [{ opacity: 0 }, { opacity: 1 }]
    : [
        { opacity: 0, transform: 'scale(0.45)' },
        { opacity: 1, transform: 'scale(1)' },
      ];
  const anim = btn.animate(frames, {
    duration: minimal ? 120 : 160,
    easing: minimal ? 'ease' : 'cubic-bezier(0.22, 1, 0.36, 1)',
  });
  bubbleAnim = anim;
  anim.onfinish = () => {
    if (bubbleAnim === anim) bubbleAnim = null;
  };
});

listen('ping:bubble_out', () => {
  stopBubbleAnim();
  let ms = 0;
  if (Motion.allows('collapse', 1) && typeof btn.animate === 'function') {
    const minimal = Motion.state.level <= 1;
    ms = minimal ? 100 : 140;
    const frames = minimal
      ? [{ opacity: 1 }, { opacity: 0 }]
      : [
          { opacity: 1, transform: 'scale(1)' },
          { opacity: 0, transform: 'scale(0.35)' },
        ];
    const anim = btn.animate(frames, {
      duration: ms,
      easing: minimal ? 'ease' : 'cubic-bezier(0.4, 0, 0.2, 1)',
      fill: 'forwards',
    });
    bubbleAnim = anim;
  }
  setTimeout(() => {
    invoke('finish_expand').catch(() => {});
  }, ms);
});

let press = null;

btn.addEventListener('pointerdown', (e) => {
  if (e.button !== 0) return;
  e.preventDefault();
  const current = { x: e.clientX, y: e.clientY, handled: false, fallback: false, moved: false };
  press = current;
  // shortcut: Windows drag/click is polled in Rust; JS fallback covers other platforms.
  current.ready = invoke('bubble_press')
    .then((handled) => {
      current.handled = Boolean(handled);
      current.fallback = !current.handled;
    })
    .catch(() => {
      current.fallback = true;
    });
});

btn.addEventListener('pointermove', (e) => {
  if (!press || !press.fallback || press.moved) return;
  if (Math.hypot(e.clientX - press.x, e.clientY - press.y) <= 4) return;
  press.moved = true;
  getCurrentWindow().startDragging().catch(() => {});
});

window.addEventListener('pointerup', async () => {
  const current = press;
  press = null;
  if (!current) return;
  await current.ready;
  if (current.handled) return;
  if (current.moved) {
    invoke('bubble_snap').catch(() => {});
    return;
  }
  invoke('expand_bubble').catch(() => {});
});

refreshSettings();
