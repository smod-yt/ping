const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const card = document.getElementById('tooltip-card');
let loadSeq = 0;

async function refreshTooltip() {
  const seq = ++loadSeq;
  let text = '';
  try {
    text = await invoke('get_tooltip');
  } catch {
    return;
  }
  if (seq !== loadSeq || typeof text !== 'string' || !text) return;
  card.textContent = text;
  const rect = card.getBoundingClientRect();
  try {
    await invoke('tooltip_ready', {
      width: Math.ceil(rect.width + 20),
      height: Math.ceil(rect.height + 20),
    });
  } catch {}
}

listen('ping:tooltip-show', () => {
  refreshTooltip();
}).catch(() => {});

listen('ping:settings', async () => {
  try {
    await Theme.load();
  } catch {}
  try {
    await Motion.load();
  } catch {}
  refreshTooltip();
}).catch(() => {});

async function init() {
  try {
    await Theme.load();
  } catch {}
  try {
    await Motion.load();
  } catch {}
  await refreshTooltip();
}

init().catch(() => {});
