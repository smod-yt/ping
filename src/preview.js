const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

const t = I18n.t;
const previewWindow = getCurrentWindow();
const root = document.documentElement;
const nameEl = document.getElementById('preview-name');
const stage = document.getElementById('preview-stage');
const imageEl = document.getElementById('preview-image');
const videoEl = document.getElementById('preview-video');
const audioBox = document.getElementById('preview-audio');
const audioNameEl = document.getElementById('preview-audio-name');
const audioEl = document.getElementById('preview-audio-el');
const errorEl = document.getElementById('preview-error');
const zoomBox = document.getElementById('preview-zoom');
const zoomResetBtn = document.getElementById('preview-zoom-reset');
const fullscreenBtn = document.getElementById('preview-fullscreen');

const FULLSCREEN_ICON =
  '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 3H5a2 2 0 0 0-2 2v3M16 3h3a2 2 0 0 1 2 2v3M8 21H5a2 2 0 0 1-2-2v-3M16 21h3a2 2 0 0 0 2-2v-3"/></svg>';
const EXIT_FULLSCREEN_ICON =
  '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 3v3a2 2 0 0 1-2 2H3M16 3v3a2 2 0 0 0 2 2h3M8 21v-3a2 2 0 0 0-2-2H3M16 21v-3a2 2 0 0 1 2-2h3"/></svg>';

const MIN_ZOOM = 0.25;
const MAX_ZOOM = 8;
let loadSeq = 0;
let fullscreen = false;
let zoom = 1;
let panX = 0;
let panY = 0;
let dragging = false;
let pointerId = null;
let dragStartX = 0;
let dragStartY = 0;
let zoomAnimTimer = 0;

function syncFullscreenUi() {
  root.classList.toggle('fullscreen', fullscreen);
  const key = fullscreen ? 'preview.exit_fullscreen' : 'preview.fullscreen';
  fullscreenBtn.innerHTML = fullscreen ? EXIT_FULLSCREEN_ICON : FULLSCREEN_ICON;
  fullscreenBtn.title = t(key);
  fullscreenBtn.setAttribute('aria-label', t(key));
}

async function setFullscreen(next) {
  try {
    await invoke('set_preview_fullscreen', { fullscreen: next });
    fullscreen = next;
    syncFullscreenUi();
    requestAnimationFrame(() => {
      if (!imageEl.hidden) {
        clampPan();
        applyTransform();
      }
    });
  } catch (err) {
    console.error('Failed to toggle fullscreen:', err);
  }
}

function applyTransform(animate = false) {
  const smooth = animate && Motion.allows('controls', 2);
  if (smooth) {
    clearTimeout(zoomAnimTimer);
    imageEl.classList.add('smooth-zoom');
    zoomAnimTimer = setTimeout(() => imageEl.classList.remove('smooth-zoom'), 240);
  } else if (!dragging) {
    clearTimeout(zoomAnimTimer);
    imageEl.classList.remove('smooth-zoom');
  }
  imageEl.style.transform = `translate(${panX}px, ${panY}px) scale(${zoom})`;
  zoomResetBtn.textContent = `${Math.round(zoom * 100)}%`;
}

function clampPan() {
  if (imageEl.hidden) return;
  const maxX = Math.max(0, (imageEl.offsetWidth * zoom - stage.clientWidth) / 2);
  const maxY = Math.max(0, (imageEl.offsetHeight * zoom - stage.clientHeight) / 2);
  panX = Math.max(-maxX, Math.min(maxX, panX));
  panY = Math.max(-maxY, Math.min(maxY, panY));
}

function resetZoom(animate = false) {
  zoom = 1;
  panX = 0;
  panY = 0;
  applyTransform(animate);
}

function zoomAt(nextZoom, clientX, clientY, animate = false) {
  if (imageEl.hidden) return;
  const clamped = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, nextZoom));
  const rect = stage.getBoundingClientRect();
  const x = clientX - rect.left - stage.clientWidth / 2;
  const y = clientY - rect.top - stage.clientHeight / 2;
  const localX = (x - panX) / zoom;
  const localY = (y - panY) / zoom;
  zoom = clamped;
  panX = x - localX * zoom;
  panY = y - localY * zoom;
  clampPan();
  applyTransform(animate);
}

function zoomAtCenter(factor) {
  const rect = stage.getBoundingClientRect();
  zoomAt(zoom * factor, rect.left + rect.width / 2, rect.top + rect.height / 2, true);
}

function showError(message) {
  errorEl.textContent = message || t('error.preview');
  errorEl.hidden = false;
}

function clearMedia() {
  imageEl.onerror = null;
  videoEl.onerror = null;
  audioEl.onerror = null;
  imageEl.hidden = true;
  imageEl.removeAttribute('src');
  imageEl.alt = '';
  zoomBox.hidden = true;
  stage.classList.remove('image-stage', 'dragging');
  dragging = false;
  pointerId = null;
  videoEl.pause();
  videoEl.hidden = true;
  videoEl.removeAttribute('src');
  videoEl.load();
  audioEl.pause();
  audioBox.hidden = true;
  audioEl.removeAttribute('src');
  audioEl.load();
  errorEl.hidden = true;
  errorEl.textContent = '';
  resetZoom();
}

function showImage(payload) {
  imageEl.hidden = false;
  zoomBox.hidden = false;
  stage.classList.add('image-stage');
  imageEl.alt = payload.name || '';
  imageEl.onerror = () => showError(t('error.preview'));
  imageEl.src = payload.data;
  resetZoom();
}

function showVideo(payload) {
  videoEl.hidden = false;
  videoEl.onerror = () => showError(t('error.preview'));
  videoEl.src = payload.data;
  videoEl.load();
}

function showAudio(payload) {
  audioBox.hidden = false;
  audioNameEl.textContent = payload.name || '';
  audioEl.onerror = () => showError(t('error.preview'));
  audioEl.src = payload.data;
  audioEl.load();
}

async function loadPayload() {
  const seq = ++loadSeq;
  let payload;
  try {
    payload = await invoke('get_attachment_preview');
  } catch (err) {
    if (seq !== loadSeq) return;
    clearMedia();
    nameEl.textContent = '';
    showError(String(err));
    return;
  }
  if (seq !== loadSeq || !payload || typeof payload.data !== 'string') return;
  clearMedia();
  nameEl.textContent = payload.name || '';
  document.title = payload.name ? `Ping — ${payload.name}` : t('preview.window_title');
  const mime = String(payload.mime || '').toLowerCase();
  if (mime.startsWith('image/')) showImage(payload);
  else if (mime.startsWith('video/')) showVideo(payload);
  else if (mime.startsWith('audio/')) showAudio(payload);
  else showError(t('error.preview'));
}

stage.addEventListener(
  'wheel',
  (e) => {
    if (imageEl.hidden) return;
    e.preventDefault();
    zoomAt(zoom * Math.exp(-e.deltaY * 0.0015), e.clientX, e.clientY, true);
  },
  { passive: false },
);

stage.addEventListener('pointerdown', (e) => {
  if (imageEl.hidden || e.button !== 0) return;
  dragging = true;
  clearTimeout(zoomAnimTimer);
  imageEl.classList.remove('smooth-zoom');
  pointerId = e.pointerId;
  dragStartX = e.clientX - panX;
  dragStartY = e.clientY - panY;
  stage.setPointerCapture(pointerId);
  stage.classList.add('dragging');
  e.preventDefault();
});

stage.addEventListener('pointermove', (e) => {
  if (!dragging || e.pointerId !== pointerId) return;
  panX = e.clientX - dragStartX;
  panY = e.clientY - dragStartY;
  clampPan();
  applyTransform();
});

function endDrag(e) {
  if (!dragging || e.pointerId !== pointerId) return;
  dragging = false;
  stage.classList.remove('dragging');
  if (stage.hasPointerCapture(pointerId)) stage.releasePointerCapture(pointerId);
  pointerId = null;
}

stage.addEventListener('pointerup', endDrag);
stage.addEventListener('pointercancel', endDrag);

stage.addEventListener('dblclick', (e) => {
  if (imageEl.hidden) return;
  if (zoom > 1.01) resetZoom(true);
  else zoomAt(2, e.clientX, e.clientY, true);
});

document.getElementById('preview-zoom-in').addEventListener('click', () => zoomAtCenter(1.25));
document.getElementById('preview-zoom-out').addEventListener('click', () => zoomAtCenter(0.8));
zoomResetBtn.addEventListener('click', () => resetZoom(true));
fullscreenBtn.addEventListener('click', () => setFullscreen(!fullscreen));
document.getElementById('preview-close').addEventListener('click', () => previewWindow.close());

window.addEventListener('resize', () => {
  if (imageEl.hidden) return;
  clampPan();
  applyTransform();
});

window.addEventListener('keydown', (e) => {
  if (e.key === 'F11') {
    e.preventDefault();
    setFullscreen(!fullscreen);
    return;
  }
  if (e.key === 'Escape') {
    e.preventDefault();
    if (fullscreen) setFullscreen(false);
    else previewWindow.close();
    return;
  }
  if (imageEl.hidden) return;
  if (e.key === '+' || e.key === '=') {
    e.preventDefault();
    zoomAtCenter(1.25);
  } else if (e.key === '-') {
    e.preventDefault();
    zoomAtCenter(0.8);
  } else if (e.key === '0') {
    e.preventDefault();
    resetZoom(true);
  }
});

listen('ping:preview-updated', () => {
  loadPayload();
});

listen('ping:settings', async () => {
  try {
    await I18n.load();
    I18n.apply(document);
  } catch {}
  syncFullscreenUi();
  try {
    await Theme.load();
  } catch {}
});

listen('ping:theme', (event) => {
  Theme.apply(event.payload);
});

async function init() {
  try {
    await I18n.load();
    I18n.apply(document);
  } catch {}
  syncFullscreenUi();
  try {
    await Theme.load();
  } catch {}
  try {
    await Motion.load();
  } catch {}
  await loadPayload();
}

init().catch((err) => {
  console.error('Preview init failed:', err);
  showError(t('error.preview'));
});
