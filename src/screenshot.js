const { invoke } = window.__TAURI__.core;

const bg = document.getElementById('bg');
const mask = document.getElementById('mask');
const selection = document.getElementById('selection');
const hint = document.getElementById('hint');

let start = null;
let dragging = false;

function cancel() {
  invoke('cancel_screenshot').catch(() => {});
}

function drawSelection(x, y, w, h) {
  selection.style.left = `${x}px`;
  selection.style.top = `${y}px`;
  selection.style.width = `${w}px`;
  selection.style.height = `${h}px`;
}

document.addEventListener('mousedown', (e) => {
  if (e.button !== 0) return;
  e.preventDefault();
  dragging = true;
  start = { x: e.clientX, y: e.clientY };
  mask.hidden = true;
  selection.hidden = false;
  drawSelection(e.clientX, e.clientY, 0, 0);
});

window.addEventListener('mousemove', (e) => {
  if (!dragging || !start) return;
  const x = Math.max(0, Math.min(start.x, e.clientX));
  const y = Math.max(0, Math.min(start.y, e.clientY));
  const right = Math.min(window.innerWidth, Math.max(start.x, e.clientX));
  const bottom = Math.min(window.innerHeight, Math.max(start.y, e.clientY));
  drawSelection(x, y, right - x, bottom - y);
});

window.addEventListener('mouseup', (e) => {
  if (!dragging || !start) return;
  dragging = false;
  const x = Math.max(0, Math.min(start.x, e.clientX));
  const y = Math.max(0, Math.min(start.y, e.clientY));
  const right = Math.min(window.innerWidth, Math.max(start.x, e.clientX));
  const bottom = Math.min(window.innerHeight, Math.max(start.y, e.clientY));
  const width = right - x;
  const height = bottom - y;
  if (width < 4 || height < 4) {
    cancel();
    return;
  }
  const region = {
    x: x / window.innerWidth,
    y: y / window.innerHeight,
    width: width / window.innerWidth,
    height: height / window.innerHeight,
  };
  invoke('take_screenshot', { region, viaHotkey: false }).catch(cancel);
});

window.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    e.preventDefault();
    cancel();
  }
});

window.addEventListener('contextmenu', (e) => e.preventDefault());

async function init() {
  try {
    await I18n.load();
    I18n.apply(document);
    hint.textContent =
      I18n.t('main.screenshot_hint') !== 'main.screenshot_hint'
        ? I18n.t('main.screenshot_hint')
        : 'Выберите область · Esc — отмена';
  } catch {}
  try {
    const url = await invoke('get_screenshot_background');
    if (typeof url !== 'string' || !url.startsWith('data:image/png;base64,')) {
      throw new Error('missing background');
    }
    await new Promise((resolve, reject) => {
      bg.onload = resolve;
      bg.onerror = reject;
      bg.src = url;
    });
    await bg.decode().catch(() => {});
    await invoke('screenshot_ready');
  } catch {
    invoke('cancel_screenshot').catch(() => {});
  }
}

init().catch(() => {
  invoke('cancel_screenshot').catch(() => {});
});
