const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

const btn = document.getElementById('bubble-btn');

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

listen('ping:settings', refreshSettings).catch(() => {});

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
