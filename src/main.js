const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const panel = document.querySelector('.panel');
const content = document.getElementById('content');
const bar = document.querySelector('.bar');
const input = document.getElementById('input');
const mirror = document.getElementById('mirror');
const mirrorText = document.getElementById('mirror-text');
const calcResult = document.getElementById('calc-result');
const sendBtn = document.getElementById('send');
const micBtn = document.getElementById('mic');
const attachBtn = document.getElementById('attach');
const quickBtn = document.getElementById('quick');
const collapseBtn = document.getElementById('collapse-btn');
const attachmentsEl = document.getElementById('attachments');
const attachErrorEl = document.getElementById('attach-error');
const sourcePopover = document.getElementById('source-popover');
const MIC_ICON = micBtn.innerHTML;
const X_ICON =
  '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"/></svg>';
const CONTEXT_WINDOW_ICON =
  '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 9h18"/></svg>';
const CONTEXT_SELECTED_ICON =
  '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 7V5a1 1 0 0 1 1-1h2M17 4h2a1 1 0 0 1 1 1v2M20 17v2a1 1 0 0 1-1 1h-2M7 20H5a1 1 0 0 1-1-1v-2M8 9h8M8 13h5"/></svg>';
const CLOSE_ANIM_MS = 150;
const COLLAPSE_FADE_MS = 120;
const COLLAPSE_ANIM_MS = 180;
const EXPAND_FADE_MS = 140;
const EXPAND_ANIM_MS = 200;
const CONFIRM_MS = 2500;
const ATTACH_MAX_FILES = 8;
const ATTACH_MAX_SIZE = 10 * 1024 * 1024;
const ATTACH_MAX_TOTAL = 20 * 1024 * 1024;
const ATTACH_HISTORY_BUDGET = 24 * 1024 * 1024;
const FILE_MIMES = {
  pdf: 'application/pdf',
  txt: 'text/plain',
  text: 'text/plain',
  log: 'text/plain',
  md: 'text/markdown',
  markdown: 'text/markdown',
  rst: 'text/plain',
  csv: 'text/csv',
  tsv: 'text/tab-separated-values',
  json: 'application/json',
  jsonl: 'application/json',
  jsonc: 'application/json',
  json5: 'application/json',
  xml: 'application/xml',
  html: 'text/html',
  htm: 'text/html',
  css: 'text/css',
  js: 'text/javascript',
  mjs: 'text/javascript',
  cjs: 'text/javascript',
  jsx: 'text/javascript',
  ts: 'text/typescript',
  tsx: 'text/typescript',
  py: 'text/x-python',
  yaml: 'application/yaml',
  yml: 'application/yaml',
  toml: 'application/toml',
  ini: 'text/plain',
  cfg: 'text/plain',
  conf: 'text/plain',
  env: 'text/plain',
  rb: 'text/plain',
  go: 'text/plain',
  rs: 'text/plain',
  java: 'text/plain',
  kt: 'text/plain',
  c: 'text/plain',
  h: 'text/plain',
  cpp: 'text/plain',
  hpp: 'text/plain',
  cs: 'text/plain',
  php: 'text/plain',
  swift: 'text/plain',
  sh: 'text/plain',
  bash: 'text/plain',
  zsh: 'text/plain',
  bat: 'text/plain',
  cmd: 'text/plain',
  ps1: 'text/plain',
  sql: 'text/plain',
  srt: 'text/plain',
  vtt: 'text/plain',
  tex: 'text/plain',
  svg: 'image/svg+xml',
  doc: 'application/msword',
  docx: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
  docm: 'application/vnd.ms-word.document.macroenabled.12',
  odt: 'application/vnd.oasis.opendocument.text',
  rtf: 'application/rtf',
  epub: 'application/epub+zip',
  xls: 'application/vnd.ms-excel',
  xlsx: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  xlsm: 'application/vnd.ms-excel.sheet.macroenabled.12',
  xlsb: 'application/vnd.ms-excel.sheet.binary.macroenabled.12',
  ods: 'application/vnd.oasis.opendocument.spreadsheet',
  ppt: 'application/vnd.ms-powerpoint',
  pps: 'application/vnd.ms-powerpoint',
  pot: 'application/vnd.ms-powerpoint',
  pptx: 'application/vnd.openxmlformats-officedocument.presentationml.presentation',
  pptm: 'application/vnd.ms-powerpoint.presentation.macroenabled.12',
  ppsx: 'application/vnd.openxmlformats-officedocument.presentationml.slideshow',
  ppsm: 'application/vnd.ms-powerpoint.slideshow.macroenabled.12',
  odp: 'application/vnd.oasis.opendocument.presentation',
};
const MIME_EXT = {
  'image/png': 'png',
  'image/jpeg': 'jpg',
  'image/gif': 'gif',
  'image/webp': 'webp',
  'image/bmp': 'bmp',
  'video/mp4': 'mp4',
  'video/webm': 'webm',
  'video/quicktime': 'mov',
  'audio/mpeg': 'mp3',
  'audio/wav': 'wav',
  'audio/ogg': 'ogg',
  'audio/webm': 'webm',
  'audio/flac': 'flac',
};

const SEND_ICON =
  '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 19V5"/><path d="M5 12l7-7 7 7"/></svg>';
const STOP_ICON =
  '<svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><rect x="5" y="5" width="14" height="14" rx="2"/></svg>';
const COPY_ICON =
  '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>';

const t = I18n.t;
const {
  evaluateExpression,
  linkCitations,
  sourceIndexForHref,
  formatContextBlock,
  formatContextTooltip,
  streamCommitEnd,
  streamCommitStep,
  screenshotHotkeyPlan,
} = window.PingPure;
const TOP_POSITIONS = new Set(['center-above', 'top-center', 'top-left', 'top-right']);

let calculatorOn = true;
let voiceInputOn = true;
let voiceLanguage = '';
let closeProtection = 3;
let collapseOnLink = false;
let collapsed = false;
let panelAnim = null;
let collapseFinishTimer = 0;
let screenshotHotkeyEnabled = true;
let screenshotRegionHotkeyEnabled = true;
let screenshotHotkeyAction = 'add';
let screenshotHotkey = 'Ctrl+S';
let screenshotRegionHotkey = 'Ctrl+Shift+S';
let autoContextEpoch = null;
let pendingAttachments = [];
let attachSeq = 0;
let menuOpen = null;
let settingsReady = Promise.resolve();
let windowSize = { collapsed: 31, expanded: 31, maxHeight: 72 };

function updatePlaceholder() {
  input.placeholder = t(messages.length ? 'main.placeholder_followup' : 'main.placeholder_idle');
}

function applyLanguage() {
  updatePlaceholder();
  sendBtn.title = busy ? t('main.stop') : t('main.send');
  micBtn.title = recognition ? t('main.voice_stop') : t('main.voice');
  document.querySelectorAll('.copy-btn').forEach((btn) => {
    if (btn.dataset.titleKey) btn.title = t(btn.dataset.titleKey);
    const label = btn.querySelector('.copy-label-text');
    if (label && btn.dataset.labelKey) {
      label.textContent = t(btn.classList.contains('copied') ? 'main.copied' : btn.dataset.labelKey);
    }
  });
  attachBtn.title = t('main.attach');
  quickBtn.title = t('main.quick_settings');
  collapseBtn.title = t('main.collapse');
  collapseBtn.setAttribute('aria-label', t('main.collapse'));
  renderAttachments();
  if (answerEl) renderAnswer();
}

function refreshLanguage() {
  return I18n.load()
    .then(applyLanguage)
    .catch(() => {});
}

function refreshTheme() {
  return Theme.load()
    .then(() => {
      contentPaddingHeight = null;
      resizeInput();
      scheduleHeight();
    })
    .catch(() => {});
}

function syncSettings() {
  settingsReady = invoke('get_settings')
    .then((settings) => {
      const topAnchor = TOP_POSITIONS.has(settings.position);
      panel.classList.toggle('top-anchor', topAnchor);
      document.body.classList.toggle('top-anchor', topAnchor);
      document.body.classList.toggle('left-anchor', /-(left)$/.test(settings.position || ''));
      document.body.classList.toggle('right-anchor', /-(right)$/.test(settings.position || ''));
      calculatorOn = settings.calculator !== false;
      voiceInputOn = settings.voice_input !== false;
      voiceLanguage = settings.voice_language || '';
      closeProtection = Math.min(4, Math.max(1, Number(settings.close_protection) || 3));
      collapseOnLink = settings.collapse_on_link === true;
      screenshotHotkeyEnabled = settings.screenshot_hotkey_enabled !== false;
      screenshotRegionHotkeyEnabled = settings.screenshot_region_hotkey_enabled !== false;
      screenshotHotkeyAction = ['add', 'replace', 'remove'].includes(settings.screenshot_hotkey_action)
        ? settings.screenshot_hotkey_action
        : 'add';
      screenshotHotkey = settings.screenshot_hotkey || 'Ctrl+S';
      screenshotRegionHotkey = settings.screenshot_region_hotkey || 'Ctrl+Shift+S';
      const pct = (value, fallback, min, max) => {
        const n = Number(value);
        return Math.min(max, Math.max(min, Number.isFinite(n) ? Math.round(n) : fallback));
      };
      const collapsed = pct(settings.window_width_collapsed_pct, 31, 20, 90);
      const expanded = pct(settings.window_width_expanded_pct, collapsed, collapsed, 90);
      windowSize = {
        collapsed,
        expanded,
        maxHeight: pct(settings.window_max_height_pct, 72, 30, 95),
      };
      updateCalc();
      applyVoiceButton();
      syncProtected();
      return Promise.all([refreshLanguage(), refreshTheme()]);
    })
    .catch((err) => {
      console.error('Failed to load settings:', err);
      showError(t('settings.load_error', { err: String(err) }));
    });
  return settingsReady;
}

function formatBytes(size) {
  if (size >= 1048576) return `${(size / 1048576).toFixed(1)} MB`;
  if (size >= 1024) return `${Math.round(size / 1024)} KB`;
  return `${size} B`;
}

function showAttachError(message) {
  attachErrorEl.textContent = message || '';
  attachErrorEl.hidden = !message;
  scheduleHeight();
}

function removeAttachment(id) {
  const index = pendingAttachments.findIndex((att) => att.id === id);
  if (index < 0) return;
  const [removed] = pendingAttachments.splice(index, 1);
  if (removed.previewUrl && removed.previewUrl.startsWith('blob:')) {
    URL.revokeObjectURL(removed.previewUrl);
  }
  renderAttachments();
  syncProtected();
}

function clearAttachments() {
  pendingAttachments.forEach((att) => {
    if (att.previewUrl && att.previewUrl.startsWith('blob:')) {
      URL.revokeObjectURL(att.previewUrl);
    }
  });
  pendingAttachments = [];
  renderedAttachmentIds = new Set();
  showAttachError('');
  renderAttachments();
}

function createMediaThumb(att) {
  const el = document.createElement('div');
  el.className = 'attachment-thumb';
  if (att.autoContext) el.classList.add('auto-context');
  el.tabIndex = 0;
  el.setAttribute('role', 'button');
  el.title = t('main.attach_open');
  el.setAttribute('aria-label', `${t('main.attach_open')}: ${att.name}`);
  const media = document.createElement(att.kind === 'image' ? 'img' : 'video');
  media.src = att.previewUrl || att.data;
  if (att.kind === 'image') {
    media.alt = att.name;
  } else {
    media.muted = true;
    media.playsInline = true;
    media.preload = 'metadata';
  }
  const openPreview = () => openAttachmentPreview(att);
  el.addEventListener('click', openPreview);
  el.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      openPreview();
    }
  });
  el.append(media);
  return el;
}

function stopAttachmentsAnim() {
  const anim = attachmentsEl._attachAnim;
  attachmentsEl._attachAnim = null;
  if (anim) {
    try {
      anim.cancel();
    } catch {}
  }
  attachmentsEl.style.height = '';
  attachmentsEl.style.overflow = '';
}

function renderAttachments() {
  if (!attachmentsEl) return;
  const prevHeight = attachmentsEl.hidden ? 0 : attachmentsEl.offsetHeight;
  stopAttachmentsAnim();
  attachmentsEl.replaceChildren();
  const nextEmpty = pendingAttachments.length === 0;
  const nextIds = new Set();
  pendingAttachments.forEach((att) => {
    const isNew = !renderedAttachmentIds.has(att.id);
    nextIds.add(att.id);
    let el;
    if (att.kind === 'context') {
      const label =
        att.contextType === 'selected'
          ? t('main.context_selected_text')
          : t('main.context_active_window');
      el = document.createElement('div');
      el.className = 'attachment-chip auto-context context-only';
      el.title = contextTooltip(att);
      el.setAttribute('aria-label', label);
      const icon = document.createElement('span');
      icon.className = 'context-chip-icon';
      icon.setAttribute('aria-hidden', 'true');
      icon.innerHTML = att.contextType === 'selected' ? CONTEXT_SELECTED_ICON : CONTEXT_WINDOW_ICON;
      el.append(icon);
    } else if (att.kind === 'image' || att.kind === 'video') {
      el = createMediaThumb(att);
    } else {
      el = document.createElement('div');
      el.className = 'attachment-chip';
      if (att.autoContext) el.classList.add('auto-context');
      if (att.kind === 'audio') {
        el.classList.add('previewable');
        el.tabIndex = 0;
        el.setAttribute('role', 'button');
        el.title = t('main.attach_open');
        el.setAttribute('aria-label', `${t('main.attach_open')}: ${att.name}`);
        const openPreview = () => openAttachmentPreview(att);
        el.addEventListener('click', openPreview);
        el.addEventListener('keydown', (e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            openPreview();
          }
        });
      }
      const badge = document.createElement('span');
      badge.className = 'attachment-badge';
      badge.textContent = (String(att.name).split('.').pop() || 'FILE').toUpperCase().slice(0, 5);
      const name = document.createElement('span');
      name.className = 'attachment-name';
      name.textContent = att.name;
      const size = document.createElement('span');
      size.className = 'attachment-size';
      size.textContent = formatBytes(att.size);
      el.append(badge, name, size);
    }
    const removeBtn = document.createElement('button');
    removeBtn.type = 'button';
    removeBtn.className = 'attachment-remove';
    removeBtn.title = t('main.attach_remove');
    removeBtn.setAttribute('aria-label', `${t('main.attach_remove')}: ${att.name}`);
    removeBtn.innerHTML = X_ICON;
    removeBtn.addEventListener('click', (e) => {
      e.stopPropagation();
      removeAttachment(att.id);
    });
    el.append(removeBtn);
    if (isNew) el.classList.add('is-new');
    attachmentsEl.append(el);
  });
  renderedAttachmentIds = nextIds;
  attachmentsEl.hidden = false;
  const nextHeight = nextEmpty ? 0 : attachmentsEl.offsetHeight;
  const canAnimate =
    geometryArmed &&
    Motion.allows('geometry') &&
    typeof attachmentsEl.animate === 'function' &&
    Math.abs(nextHeight - prevHeight) > 0.5;
  if (canAnimate) {
    // Clip only reveal/hide and multi-row changes; in a single row the taller
    // thumbnail fits above/below the animated box and must not look half-clipped.
    const singleRow =
      prevHeight > 0 && nextHeight > 0 && Math.max(prevHeight, nextHeight) <= 51;
    attachmentsEl.style.overflow = singleRow ? 'visible' : 'hidden';
    const anim = attachmentsEl.animate(
      [{ height: `${prevHeight}px` }, { height: `${nextHeight}px` }],
      {
        duration: Motion.state.level >= 3 ? 220 : 160,
        easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
      },
    );
    attachmentsEl._attachAnim = anim;
    const tick = () => {
      if (attachmentsEl._attachAnim !== anim) return;
      flushGeometryNow();
      requestAnimationFrame(tick);
    };
    anim.finished
      .catch(() => {})
      .then(() => {
        if (attachmentsEl._attachAnim !== anim) return;
        attachmentsEl._attachAnim = null;
        attachmentsEl.style.height = '';
        attachmentsEl.style.overflow = '';
        attachmentsEl.hidden = nextEmpty;
        flushGeometryNow();
      });
    requestAnimationFrame(tick);
    return;
  }
  attachmentsEl.hidden = nextEmpty;
  scheduleHeight();
}

function screenshotName() {
  const now = new Date();
  const pad = (value) => String(value).padStart(2, '0');
  return `screenshot-${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}-${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}.png`;
}

function dataUrlSize(data) {
  const comma = data.indexOf(',');
  const payload = comma >= 0 ? data.length - comma - 1 : data.length;
  return Math.floor((payload * 3) / 4);
}

function addAttachmentData(payload) {
  if (!payload || typeof payload.data !== 'string') return;
  const kind = ['image', 'file', 'audio', 'video'].includes(payload.kind) ? payload.kind : null;
  if (!kind) return;
  const fail = (message) => {
    if (!payload.silent) showAttachError(message);
  };
  if (!payload.silent) showAttachError('');
  const name = String(payload.name || 'attachment');
  const mime = String(payload.mime || 'application/octet-stream');
  const size = Number(payload.size) > 0 ? Number(payload.size) : dataUrlSize(payload.data);
  if (pendingAttachments.filter((att) => att.kind !== 'context').length >= ATTACH_MAX_FILES) {
    fail(t('main.attach_error_count', { max: ATTACH_MAX_FILES }));
    return;
  }
  if (size > ATTACH_MAX_SIZE) {
    fail(
      t('main.attach_error_size', {
        name,
        max: Math.round(ATTACH_MAX_SIZE / 1048576),
      }),
    );
    return;
  }
  const total = pendingAttachments.reduce((sum, att) => sum + att.size, 0) + size;
  if (total > ATTACH_MAX_TOTAL) {
    fail(t('main.attach_error_total', { max: Math.round(ATTACH_MAX_TOTAL / 1048576) }));
    return;
  }
  const previewUrl = kind === 'image' || kind === 'video' ? payload.data : '';
  pendingAttachments.push({
    id: ++attachSeq,
    kind,
    mime,
    name,
    size,
    data: payload.data,
    previewUrl,
    autoContext: payload.autoContext === true,
    isScreenshot: payload.isScreenshot === true,
  });
  renderAttachments();
  disarmClose();
  syncProtected();
}

function contextTooltip(att) {
  return formatContextTooltip(att, {
    selected: t('context.selected_text'),
    selectedLabel: t('main.context_selected_text'),
    activeWindow: t('context.active_window'),
    windowTitle: t('context.window_title'),
    processName: t('context.process_name'),
  });
}

function addContextAttachment(entry) {
  showAttachError('');
  const contextType = entry.contextType === 'selected' ? 'selected' : 'window';
  const label =
    contextType === 'selected' ? t('main.context_selected_text') : t('main.context_active_window');
  pendingAttachments.push({
    id: ++attachSeq,
    kind: 'context',
    contextType,
    text: String(entry.text || ''),
    windowTitle: String(entry.windowTitle || ''),
    processName: String(entry.processName || ''),
    name: label,
    size: 0,
    autoContext: true,
    isScreenshot: false,
  });
  renderAttachments();
  syncProtected();
}

function removeScreenshots() {
  const keep = [];
  for (const att of pendingAttachments) {
    if (!att.isScreenshot) {
      keep.push(att);
      continue;
    }
    if (att.previewUrl && att.previewUrl.startsWith('blob:')) URL.revokeObjectURL(att.previewUrl);
  }
  pendingAttachments = keep;
  renderAttachments();
  syncProtected();
}

function addScreenshotAttachment(data, { hotkey = false, autoContext = false } = {}) {
  if (typeof data !== 'string' || !data.startsWith('data:image/png;base64,')) return;
  if (hotkey) {
    const plan = screenshotHotkeyPlan(pendingAttachments, screenshotHotkeyAction);
    if (plan.remove) removeScreenshots();
    if (!plan.add) return;
  }
  addAttachmentData({
    kind: 'image',
    mime: 'image/png',
    name: screenshotName(),
    size: dataUrlSize(data),
    data,
    autoContext,
    isScreenshot: true,
    silent: autoContext,
  });
}

function openAttachmentPreview(att) {
  if (!att || typeof att.data !== 'string' || !att.data.startsWith('data:')) return;
  invoke('open_attachment_preview', {
    data: att.data,
    name: att.name || '',
    mime: att.mime || '',
  }).catch((err) => showAttachError(String(err)));
}

function resolveAttachmentKind(file) {
  const type = String(file.type || '').toLowerCase();
  const ext = String(file.name || '').split('.').pop().toLowerCase();
  const byExt = FILE_MIMES[ext];
  if (byExt) return { kind: 'file', mime: byExt };
  if (type.startsWith('image/')) return { kind: 'image', mime: type };
  if (type.startsWith('video/')) return { kind: 'video', mime: type };
  if (type.startsWith('audio/')) return { kind: 'audio', mime: type };
  const fileMimes = new Set(Object.values(FILE_MIMES));
  if (type && fileMimes.has(type)) return { kind: 'file', mime: type };
  if (type.startsWith('text/')) return { kind: 'file', mime: type };
  return null;
}

function pastedFileName(file, kind, mime) {
  const name = String(file.name || '').trim();
  if (name) return name;
  const ext = MIME_EXT[mime] || { image: 'png', video: 'mp4', audio: 'mp3' }[kind] || 'bin';
  const now = new Date();
  const pad = (value) => String(value).padStart(2, '0');
  const stamp = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}-${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}`;
  return `pasted-${kind}-${stamp}.${ext}`;
}

function readFileDataUrl(file) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result || ''));
    reader.onerror = () => reject(reader.error || new Error('read failed'));
    reader.readAsDataURL(file);
  });
}

// Mirrors backend capability/protocol checks so unsupported clipboard content is refused immediately.
function attachmentSupportedByModel(qs, kind, mime) {
  if (!qs) return true;
  // Documents are extracted to text locally, so every model can read them.
  if (kind === 'file') return true;
  const providers = Array.isArray(qs.providers) ? qs.providers : [];
  const provider = providers.find((p) => p.id === qs.active_provider) || null;
  const model = provider?.models?.find((m) => m.id === qs.active_model) || null;
  const caps = model?.capabilities || {};
  const capOk = {
    image: Boolean(caps.supports_images),
    file: Boolean(caps.supports_files),
    audio: Boolean(caps.supports_audio),
    video: Boolean(caps.supports_video),
  }[kind];
  if (!capOk) return false;
  const protocol = provider?.protocol || '';
  if (protocol === 'cohere_native') return kind === 'image';
  if (protocol === 'anthropic_native') {
    return kind === 'image' || (kind === 'file' && String(mime).toLowerCase() === 'application/pdf');
  }
  if (protocol === 'openai_responses' && kind === 'video') {
    return provider?.id === 'openrouter';
  }
  return true;
}

function clipboardFiles(data) {
  if (!data) return [];
  const files = [];
  if (data.items) {
    for (const item of data.items) {
      if (item.kind !== 'file') continue;
      const file = item.getAsFile();
      if (file) files.push(file);
    }
  }
  if (!files.length && data.files) {
    for (const file of data.files) if (file) files.push(file);
  }
  return files;
}

async function addPastedFiles(files) {
  if (!files.length) return;
  let qs = null;
  try {
    qs = await invoke('get_quick_settings');
  } catch {}
  for (const file of files) {
    const resolved = resolveAttachmentKind(file);
    const fallbackName = String(file.name || '').trim() || 'attachment';
    if (!resolved) {
      showAttachError(t('main.attach_error_type', { name: fallbackName }));
      continue;
    }
    const name = pastedFileName(file, resolved.kind, resolved.mime);
    if (!attachmentSupportedByModel(qs, resolved.kind, resolved.mime)) {
      showAttachError(
        t('main.attach_error_unsupported', { kind: t(`attachment.kind_${resolved.kind}`) }),
      );
      continue;
    }
    if (file.size > ATTACH_MAX_SIZE) {
      showAttachError(
        t('main.attach_error_size', {
          name: fallbackName,
          max: Math.round(ATTACH_MAX_SIZE / 1048576),
        }),
      );
      continue;
    }
    let data;
    try {
      data = await readFileDataUrl(file);
    } catch {
      showAttachError(t('main.attach_error_read', { name: fallbackName }));
      continue;
    }
    addAttachmentData({
      kind: resolved.kind,
      mime: resolved.mime,
      name,
      size: file.size,
      data,
    });
  }
}

// Keeps IPC payloads bounded: older heavy attachments in history become text notes.
function pruneHistoryAttachments(list) {
  let total = 0;
  for (let i = list.length - 1; i >= 0; i--) {
    const content = list[i].content;
    if (!Array.isArray(content)) continue;
    list[i].content = content.map((part) => {
      if (
        !part ||
        typeof part !== 'object' ||
        !part.data ||
        !['image', 'file', 'audio', 'video'].includes(part.type)
      ) {
        return part;
      }
      if (total + part.data.length > ATTACH_HISTORY_BUDGET) {
        return { type: 'text', text: t('main.attach_omitted', { name: part.name || part.type }) };
      }
      total += part.data.length;
      return part;
    });
  }
}

function setMenuState(menu) {
  menuOpen = menu === 'attach' || menu === 'quick' ? menu : null;
  attachBtn.classList.toggle('active', menuOpen === 'attach');
  quickBtn.classList.toggle('active', menuOpen === 'quick');
  attachBtn.setAttribute('aria-expanded', String(menuOpen === 'attach'));
  quickBtn.setAttribute('aria-expanded', String(menuOpen === 'quick'));
}

function toggleMenu(kind) {
  const row = document.querySelector('.bar-row')?.getBoundingClientRect();
  invoke('toggle_menu', {
    menu: kind,
    anchorLeft: row ? row.left : null,
    anchorTop: row ? row.top : null,
    anchorBottom: row ? row.bottom : null,
  }).catch((err) => showAttachError(String(err)));
}

const pingEl = document.createElement('span');
pingEl.className = 'ping-signal';
pingEl.setAttribute('aria-hidden', 'true');
pingEl.innerHTML =
  '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="5.53" stroke-linecap="round"><path class="ping-arc ping-arc-inner" d="M3.89 11.68A8.34 8.34 0 0 1 12.23 20.02"/><path class="ping-arc ping-arc-outer" d="M3.89 3.81A16.21 16.21 0 0 1 20.1 20.02"/><circle class="ping-dot" cx="3.89" cy="20.02" r="2.77" fill="currentColor" stroke="none"/></svg>';

const THOUGHTS_CHEVRON =
  '<svg class="thoughts-chevron" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6 6-6"/></svg>';
const SEARCH_ICON =
  '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></svg>';
const SOURCE_ICON =
  '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10 13a5 5 0 0 0 7.1.1l2-2a5 5 0 0 0-7.1-7.1l-1.1 1.1"/><path d="M14 11a5 5 0 0 0-7.1-.1l-2 2A5 5 0 0 0 12 20l1.1-1.1"/></svg>';

let messages = [];
let busy = false;
let answerEl = null;
let answerBody = null;
let answerActions = null;
let answerText = '';
let answerRenderedText = '';
let reasoningText = '';
let reasoningRenderedText = '';
let statusText = '';
let thoughtsEl = null;
let thoughtsToggle = null;
let thoughtsLabel = null;
let thoughtsBody = null;
let thoughtsText = null;
let thoughtsOpen = false;
let thoughtsStick = true;
let sources = [];
let searchActive = false;
let searchLogText = '';
let searchRenderedText = '';
let searchOpen = false;
let searchStick = true;
let webSearchEl = null;
let searchToggleEl = null;
let searchLabelEl = null;
let searchBodyEl = null;
let searchLogEl = null;
let searchLogTextEl = null;
let webSearchResultsEl = null;
let webSearchHeadTitle = null;
let webSearchCountEl = null;
let sourceChipsEl = null;
let heightRaf = 0;
let renderRaf = 0;
let stickToBottom = true;
let lastScrollTop = 0;
let scrollPending = false;
let scrollFrameAt = 0;
let lastAutoScrollAt = 0;
let answerCommitEnd = 0;
let geometryArmed = false;
let geometryWidth = 0;
let geometryHeight = 0;
let geometryLastFrame = 0;
let geometryAnimating = false;
let geometryImmediate = false;
let geometryReportInFlight = false;
let geometryPendingReport = null;
let geometryWaiters = [];
let geometryLastReportKey = '';
let geometryLastReportHeight = 0;
let geometryReportTimer = 0;
let geometryLastReportAt = 0;
let geometryMeasurePending = true;
let geometryTarget = { expanded: false, outerW: 0, outerH: 0, minH: 0, barHeight: 0, scrollHeight: 0 };
let geometryLastPanelW = '';
let geometryLastPanelH = '';
let geometryLastInputH = '';
let highlightRefreshTimer = 0;
let highlightLastRunAt = 0;
let promptFlight = null;
let contentPaddingHeight = null;
let inputHeight = 0;
let inputTargetHeight = 0;
const GEOMETRY_TAU = 0.06;
const GEOMETRY_REPORT_MS = 80;
let renderedAttachmentIds = new Set();
let searchChipsKey = '';
const MAX_INPUT_H = 120;

function resizeInput() {
  if (!inputHeight) inputHeight = input.offsetHeight;
  const current = inputHeight;
  input.style.height = 'auto';
  const next = Math.max(1, Math.min(input.scrollHeight, MAX_INPUT_H));
  input.style.height = `${current}px`;
  inputTargetHeight = next;
  if (!geometryArmed || !Motion.allows('geometry')) {
    inputHeight = next;
    input.style.height = `${inputHeight}px`;
  }
}

function calcFor(value) {
  if (!calculatorOn) return null;
  const trimmed = value.trim();
  if (
    !trimmed ||
    trimmed.length > 120 ||
    /[\r\n]/.test(trimmed) ||
    !/[\d)]\s*[-+*/^%×÷]/.test(trimmed)
  ) {
    return null;
  }
  return evaluateExpression(trimmed);
}

function updateCalc() {
  const raw = input.value;
  const result = calcFor(raw);
  mirrorText.textContent = result === null ? '' : raw;
  calcResult.textContent = result === null ? '' : `${/\s$/.test(raw) ? '' : ' '}= ${result}`;
  mirror.scrollTop = input.scrollTop;
}

const esc = (s) =>
  s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);

// GFM via marked (tables, lists, headings, quotes, links, code); DOMPurify strips unsafe HTML.
marked.setOptions({ gfm: true, breaks: true });
const SANITIZE_OPTS = { FORBID_TAGS: ['img'], FORBID_ATTR: ['style'] };
const md = (src) => DOMPurify.sanitize(marked.parse(linkCitations(src, sources)), SANITIZE_OPTS);

const PLAIN_LANGS = new Set(['text', 'plain', 'plaintext', 'txt', 'none']);

// highlight.js auto-detection is unreliable on short snippets, so common shapes are matched first.
function detectLanguage(s) {
  const t = s.trim();
  if (!t) return '';
  if (/^[\[{]/.test(t)) {
    try {
      JSON.parse(t);
      return 'json';
    } catch {}
  }
  if (/<\?php\b/.test(t)) return 'php';
  if (/^<(?:!doctype|!--|\?xml|[a-z][\w-]*(?:\s|>|\/))/i.test(t)) return 'xml';
  if (/^#!.*\b(?:ba|z|k)?sh\b|^\$\s|^(?:docker|kubectl|npm|npx|yarn|pnpm|git|curl|wget|sudo|echo|cd|ls|cat|mkdir|chmod|export)\b/m.test(t)) return 'bash';
  if (
    (/^(?:async\s+)?def\s+\w+\s*\(|^(?:class\s+\w+.*:|from\s+[\w.]+\s+import\s+|import\s+\w+\s*$)/m.test(t) &&
      !/\b(?:function|const|let|var)\b/.test(t)) ||
    (/^\s*(?:if|for|while|with|elif|else)\b.*:\s*$/m.test(t) && !/[{}]/.test(t))
  ) {
    return 'python';
  }
  if (/^\s*(?:pub\s+)?fn\s+\w+|^\s*(?:use|mod)\s+\w+::|\blet\s+mut\b/m.test(t)) return 'rust';
  if (/^\s*package\s+\w+\s*$/m.test(t) && /^\s*func\s+/m.test(t)) return 'go';
  if (/^\s*#include\s*[<"]/m.test(t)) return 'cpp';
  if (/\busing\s+System\b|\bConsole\.WriteLine\b/.test(t)) return 'csharp';
  if (/\bimport\s+java\.|\bpublic\s+static\s+void\s+main\b|\bSystem\.out\.print/.test(t)) return 'java';
  if (/^\s*fun\s+\w+\s*\(/m.test(t) && /\bval\s+\w+\s*=/.test(t)) return 'kotlin';
  if (/\b(?:const|let|var)\s+\w+\s*(?::[^=\n]+)?=|\bfunction\s+\w*\s*\(|=>|\bconsole\.\w+\(|^\s*(?:import|export)\b/m.test(t)) {
    if (
      /\b(?:const|let|var)\s+\w+\s*:|\binterface\s+\w+|\btype\s+\w+\s*=|\bas\s+(?:const|string|number)\b|:\s*(?:string|number|boolean|void|unknown|any|never)\b/m.test(t)
    ) {
      return 'typescript';
    }
    return 'javascript';
  }
  if (/^[^{}]*\{[^{}]*:[^{}]*;?[^{}]*\}/.test(t) && /(?:^|\n)\s*[.#@a-z][^{}\n]*\s*\{/i.test(t)) return 'css';
  if (/^\s*(?:SELECT|INSERT|UPDATE|DELETE|CREATE|ALTER|DROP)\b/i.test(t)) return 'sql';
  if (/^---\s*$/m.test(t) || (/^[\w.-]+:\s+\S.*$/m.test(t) && !/[{};]/.test(t))) return 'yaml';
  return '';
}

function markCitationLinks(root) {
  root.querySelectorAll('a[href]').forEach((a) => {
    const index = sourceIndexForHref(a.getAttribute('href') || '', a.href, sources);
    if (index < 0) return;
    a.classList.add('citation-link');
    a.dataset.sourceIndex = String(index);
  });
}

// Highlighting is memoized by language + source so unchanged blocks are never
// re-highlighted while the answer streams.
const highlightCache = new Map();
const HIGHLIGHT_THROTTLE_MS = 120;

function highlightCode(raw, fence) {
  const key = `${fence}\u0000${raw}`;
  const cached = highlightCache.get(key);
  if (cached) return cached;
  const lang = fence && !PLAIN_LANGS.has(fence) ? hljs.getLanguage(fence) : null;
  let html = null;
  let langName;
  if (lang) {
    html = hljs.highlight(raw, { language: fence, ignoreIllegals: true }).value;
    langName = lang.name;
  } else if (fence && !PLAIN_LANGS.has(fence)) {
    langName = fence;
  } else if (!fence) {
    const auto = hljs.highlightAuto(raw);
    const guess = detectLanguage(raw) || (auto.relevance > 0 ? auto.language : '');
    const guessLang = guess && hljs.getLanguage(guess);
    if (guessLang) {
      html = hljs.highlight(raw, { language: guess, ignoreIllegals: true }).value;
      langName = guessLang.name;
    } else {
      langName = t('main.text_lang');
    }
  } else {
    langName = t('main.text_lang');
  }
  const result = { html, langName };
  if (highlightCache.size >= 96) highlightCache.delete(highlightCache.keys().next().value);
  highlightCache.set(key, result);
  return result;
}

function codeLabel(raw, fence) {
  const lang = fence && !PLAIN_LANGS.has(fence) ? hljs.getLanguage(fence) : null;
  if (lang) return lang.name;
  if (fence && !PLAIN_LANGS.has(fence)) return fence;
  if (!fence) {
    const guess = detectLanguage(raw);
    const guessLang = guess && hljs.getLanguage(guess);
    if (guessLang) return guessLang.name;
  }
  return t('main.text_lang');
}

function ensureCodeState(codeEl) {
  let state = codeEl._codeState;
  if (state) return state;
  const cls = [...codeEl.classList].find((c) => c.startsWith('language-'));
  const fence = cls ? cls.slice('language-'.length).toLowerCase() : '';
  const raw = codeEl.textContent.replace(/\n$/, '');
  state = {
    fence,
    displayRaw: raw,
    tokenRaw: null,
    tailNode: null,
    langName: '',
    dirty: true,
  };
  codeEl._codeState = state;
  return state;
}

function updateCodeContent(codeEl, state, raw) {
  if (state.displayRaw === raw) return;
  if (raw.startsWith(state.displayRaw)) {
    const delta = raw.slice(state.displayRaw.length);
    if (state.tokenRaw !== null) {
      // Keep existing highlighted tokens intact and append only the new tail
      // until the next throttled highlight snapshot is ready.
      if (
        state.tailNode &&
        state.tailNode.parentNode === codeEl &&
        state.tailNode.nextSibling === null
      ) {
        state.tailNode.data += delta;
      } else {
        state.tailNode = document.createTextNode(delta);
        codeEl.append(state.tailNode);
      }
    } else if (codeEl.childNodes.length === 1 && codeEl.firstChild.nodeType === 3) {
      codeEl.firstChild.data = raw;
    } else {
      codeEl.textContent = raw;
    }
  } else {
    codeEl.textContent = raw;
    codeEl.classList.remove('hljs');
    state.tokenRaw = null;
    state.tailNode = null;
  }
  state.displayRaw = raw;
  state.dirty = true;
}

function syncCodeBlock(oldBlock, newBlock) {
  const oldCode = oldBlock.querySelector('pre > code');
  const newCode = newBlock.querySelector('pre > code');
  if (!oldCode || !newCode) return;
  const state = ensureCodeState(oldCode);
  const oldLabel = oldBlock.querySelector('.code-lang');
  const newLabel = newBlock.querySelector('.code-lang');
  if (oldLabel && newLabel) {
    const label = state.langName || newLabel.textContent;
    if (oldLabel.textContent !== label) oldLabel.textContent = label;
  }
  const cls = [...newCode.classList].find((c) => c.startsWith('language-'));
  const fence = cls ? cls.slice('language-'.length).toLowerCase() : '';
  if (state.fence !== fence) {
    state.fence = fence;
    state.dirty = true;
  }
  updateCodeContent(oldCode, state, newCode.textContent.replace(/\n$/, ''));
}

function applyCodeHighlight(codeEl, state) {
  const raw = state.displayRaw;
  const result = highlightCode(raw, state.fence);
  let fragment;
  if (result.html !== null) {
    const template = document.createElement('template');
    template.innerHTML = DOMPurify.sanitize(result.html, SANITIZE_OPTS);
    fragment = template.content;
    codeEl.classList.add('hljs');
  } else {
    fragment = document.createDocumentFragment();
    fragment.append(document.createTextNode(raw));
    codeEl.classList.remove('hljs');
  }
  // Swap in the finished snapshot in one operation; never clear the container
  // before the replacement is ready.
  codeEl.replaceChildren(fragment);
  state.tokenRaw = raw;
  state.tailNode = null;
  state.langName = result.langName;
  state.dirty = false;
  const label = codeEl.closest('.code-block')?.querySelector('.code-lang');
  if (label && label.textContent !== result.langName) label.textContent = result.langName;
}

function runCodeHighlight() {
  if (highlightRefreshTimer) {
    clearTimeout(highlightRefreshTimer);
    highlightRefreshTimer = 0;
  }
  highlightLastRunAt = performance.now();
  if (!answerBody) return;
  answerBody.querySelectorAll('.code-block pre > code').forEach((codeEl) => {
    const state = ensureCodeState(codeEl);
    if (state.dirty) applyCodeHighlight(codeEl, state);
  });
}

function scheduleHighlight() {
  if (highlightRefreshTimer) return;
  const wait = Math.max(
    16,
    HIGHLIGHT_THROTTLE_MS - (performance.now() - highlightLastRunAt),
  );
  highlightRefreshTimer = setTimeout(() => {
    highlightRefreshTimer = 0;
    runCodeHighlight();
  }, wait);
}

function enhanceCode(root) {
  root.querySelectorAll('pre > code').forEach((codeEl) => {
    const pre = codeEl.parentElement;
    const raw = codeEl.textContent.replace(/\n$/, '');
    const cls = [...codeEl.classList].find((c) => c.startsWith('language-'));
    const fence = cls ? cls.slice('language-'.length).toLowerCase() : '';
    codeEl.textContent = raw;

    const block = document.createElement('div');
    block.className = 'code-block';
    const head = document.createElement('div');
    head.className = 'code-head';
    const label = document.createElement('span');
    label.className = 'code-lang';
    label.textContent = codeLabel(raw, fence);
    const btn = createCopyButton('code-copy', 'main.code_copy', 'main.code_copy_title');
    head.append(label, btn);
    pre.replaceWith(block);
    block.append(head, pre);
  });
}

function createCopyButton(className, labelKey, titleKey) {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = `copy-btn ${className}`;
  btn.dataset.labelKey = labelKey;
  btn.dataset.titleKey = titleKey;
  btn.title = t(titleKey);
  btn.innerHTML = COPY_ICON;
  const label = document.createElement('span');
  label.className = 'copy-label';
  const labelText = document.createElement('span');
  labelText.className = 'copy-label-text';
  labelText.textContent = t(labelKey);
  label.append(labelText);
  btn.append(label);
  return btn;
}

async function copyText(text, btn) {
  let ok = false;
  try {
    await navigator.clipboard.writeText(text);
    ok = true;
  } catch {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.setAttribute('readonly', '');
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.append(ta);
    ta.focus();
    ta.select();
    try {
      ok = document.execCommand('copy');
    } catch {}
    ta.remove();
  }
  if (!ok || !btn) return;
  const label = btn.querySelector('.copy-label-text');
  btn.classList.add('copied');
  if (label) label.textContent = t('main.copied');
  clearTimeout(btn._copyTimer);
  btn._copyTimer = setTimeout(() => {
    btn.classList.remove('copied');
    if (label && btn.dataset.labelKey) label.textContent = t(btn.dataset.labelKey);
  }, 1500);
}

function cancelSmoothScroll() {
  scrollPending = false;
}

function setScrollTop(value) {
  content.scrollTop = value;
  // Reading scrollTop back here would force a synchronous layout after every scroll write.
  lastScrollTop = value;
}

// Remaining bottom clip of a line still revealing; used to keep scroll and the
// bottom indicator on the unclipped edge instead of the final layout edge.
function revealRemaining(el) {
  const anim = el && el._streamReveal;
  if (!anim) return 0;
  let linear = 0;
  if (anim.playState === 'finished') linear = 1;
  else {
    const time = Number(anim.currentTime);
    if (Number.isFinite(time)) {
      linear = Math.min(1, Math.max(0, time / (el._streamRevealDuration || 340)));
    }
  }
  if (linear >= 1) return 0;
  return Math.max(0, (el._streamRevealHidden || 0) * (1 - flightEase(linear)));
}

// Bottom clip still hidden by any growing answer block; scroll and the sticky
// indicator follow the revealed edge instead of the final layout edge.
function pendingRevealHidden() {
  if (!answerEl) return 0;
  let hidden = 0;
  if (answerBody && !answerBody.hidden) {
    for (const el of answerBody.children) {
      const remaining = revealRemaining(el);
      if (remaining > hidden) hidden = remaining;
    }
  }
  if (hidden > 0.01) return hidden;
  if (thoughtsEl && !thoughtsEl.hidden && thoughtsOpen && thoughtsText) {
    return revealRemaining(thoughtsText);
  }
  if (webSearchEl && !webSearchEl.hidden && searchOpen && searchLogTextEl) {
    return revealRemaining(searchLogTextEl);
  }
  return 0;
}

function cachedScrollEnd(revealHidden = 0) {
  if (content.hidden) return 0;
  // Panel border (2) + body padding (20); content fills everything above the bar.
  const client = Math.max(0, geometryHeight - 22 - geometryTarget.barHeight);
  return Math.max(0, geometryTarget.scrollHeight - revealHidden - client);
}

// Advances smooth auto-scroll one step inside geometryFrame so panel and scroll share a frame.
function stepAutoScroll(now, immediate, current, alpha, revealHidden) {
  if (!stickToBottom || content.hidden) {
    scrollPending = false;
    return;
  }
  const goal = cachedScrollEnd(revealHidden);
  const diff = goal - current;
  const smooth = Motion.allows('stream') && !Motion.reducedOS();
  if (immediate || !smooth || Math.abs(diff) <= 0.6) {
    if (Math.abs(diff) > 0.02) {
      lastAutoScrollAt = now;
      setScrollTop(goal);
    }
    scrollPending = false;
    return;
  }
  if (alpha <= 0) {
    scrollPending = true;
    return;
  }
  lastAutoScrollAt = now;
  let next = current + diff * alpha;
  if (Math.abs(goal - next) <= 0.5) next = goal;
  setScrollTop(next);
  scrollPending = Math.abs(goal - next) > 0.6;
}

function scrollContentToBottom(immediate = false) {
  if (content.hidden) return;
  if (immediate || !Motion.allows('stream') || Motion.reducedOS()) {
    const target = Math.max(0, content.scrollHeight - content.clientHeight);
    cancelSmoothScroll();
    lastAutoScrollAt = performance.now();
    setScrollTop(target);
    return;
  }
  scrollPending = true;
  scheduleHeight();
}

function themeWindowGeometry() {
  const w = Theme.current && Theme.current.window;
  const num = (value, fallback) => (Number.isFinite(value) ? value : fallback);
  const screenW = Math.max(1, (window.screen && window.screen.width) || window.innerWidth);
  const pct = (value, fallback, min, max) => {
    const n = Number(value);
    const clamped = Math.min(max, Math.max(min, Number.isFinite(n) ? Math.round(n) : fallback));
    return clamped / 100;
  };
  const collapsedPct = pct(windowSize.collapsed, 31, 20, 90);
  const expandedPct = Math.max(collapsedPct, pct(windowSize.expanded, 31, 20, 90));
  const collapsedMin = num(w && w.collapsed_min_width, 340);
  const expandedMin = num(w && w.expanded_min_width, 340);
  return {
    collapsed_width: Math.max(collapsedMin, screenW * collapsedPct),
    collapsed_min_width: collapsedMin,
    collapsed_max_width: screenW,
    expanded_width: Math.max(expandedMin, screenW * expandedPct),
    expanded_min_width: expandedMin,
    expanded_max_width: screenW,
    min_height: num(w && w.min_height, 52),
  };
}

function approachValue(current, target, alpha, epsilon) {
  const next = current + (target - current) * alpha;
  if (Math.abs(target - next) <= epsilon) return target;
  return next;
}

function contentMinViewportHeight() {
  if (contentPaddingHeight === null) {
    const style = getComputedStyle(content);
    contentPaddingHeight =
      (parseFloat(style.paddingTop) || 0) + (parseFloat(style.paddingBottom) || 0);
  }
  return contentPaddingHeight;
}

function measureGeometry() {
  const expanded = !content.hidden;
  const barHeight = bar.offsetHeight;
  const scrollHeight = expanded ? content.scrollHeight : 0;
  // Panel border (2) plus the transparent body padding used for the drop shadow.
  const desiredHeight = scrollHeight + barHeight + 2 + 20;
  const geo = themeWindowGeometry();
  const key = expanded ? 'expanded' : 'collapsed';
  const canvasW = Math.max(1, window.innerWidth);
  const canvasH = Math.max(1, window.innerHeight);
  const wantedW = Math.min(
    geo[`${key}_max_width`],
    Math.max(geo[`${key}_min_width`], geo[`${key}_width`]),
  );
  const outerW = Math.min(canvasW, wantedW);
  // The toolbar/attachments and the chat padding always fit inside the panel,
  // even while the height animates.
  const contentMin = expanded ? contentMinViewportHeight() : 0;
  const minH = Math.min(
    canvasH,
    Math.max(geo.min_height, barHeight + 2 + 20 + contentMin),
  );
  const outerH = Math.min(canvasH, Math.max(minH, desiredHeight));
  geometryTarget = { expanded, outerW, outerH, minH, barHeight, scrollHeight };
}

function geometryReportKey(expanded, width, height, animate) {
  return `${expanded ? 1 : 0}:${width.toFixed(2)}:${height.toFixed(2)}:${animate ? 1 : 0}`;
}

function settleGeometryWaiters() {
  if (geometryReportInFlight || geometryPendingReport || geometryReportTimer) return;
  const waiters = geometryWaiters;
  geometryWaiters = [];
  for (const resolve of waiters) resolve();
}

function afterGeometryReport() {
  if (!geometryReportInFlight && !geometryPendingReport && !geometryReportTimer) {
    return Promise.resolve();
  }
  return new Promise((resolve) => geometryWaiters.push(resolve));
}

function flushGeometryReport() {
  if (geometryReportTimer) {
    clearTimeout(geometryReportTimer);
    geometryReportTimer = 0;
  }
  if (geometryReportInFlight || !geometryPendingReport) {
    settleGeometryWaiters();
    return;
  }
  const payload = geometryPendingReport;
  geometryPendingReport = null;
  if (payload.key === geometryLastReportKey) {
    settleGeometryWaiters();
    return;
  }
  geometryReportInFlight = true;
  geometryLastReportKey = payload.key;
  geometryLastReportHeight = payload.height;
  geometryLastReportAt = performance.now();
  invoke('set_height', {
    height: payload.height,
    expanded: payload.expanded,
    animate: payload.animate,
  })
    .catch(() => {})
    .finally(() => {
      geometryReportInFlight = false;
      if (geometryPendingReport) flushGeometryReport();
      else settleGeometryWaiters();
    });
}

// Reports window region size as soon as the target grows so the region never trails
// the animating panel; shrinking targets are batched, the resting target is sent at once.
function reportGeometry(expanded, width, height, animate) {
  const key = geometryReportKey(expanded, width, height, animate);
  const pending = geometryPendingReport;
  if (key === geometryLastReportKey && !pending) return;
  if (pending && pending.key === key) return;
  geometryPendingReport = { expanded, width, height, animate, key };
  if (geometryReportInFlight) return;
  const grew = height > geometryLastReportHeight + 0.01;
  const changedMode =
    !animate || (pending && (pending.expanded !== expanded || pending.width !== width));
  const wait = GEOMETRY_REPORT_MS - (performance.now() - geometryLastReportAt);
  if (changedMode || grew || wait <= 0) {
    flushGeometryReport();
  } else if (!geometryReportTimer) {
    geometryReportTimer = setTimeout(() => {
      geometryReportTimer = 0;
      flushGeometryReport();
    }, wait);
  }
}

function geometryFrame(now) {
  heightRaf = 0;
  const immediate = geometryImmediate;
  geometryImmediate = false;
  const allowAnimate = geometryArmed && Motion.allows('geometry');
  const shouldAnimate = allowAnimate && !immediate;
  if (geometryMeasurePending || !geometryTarget.outerH) {
    geometryMeasurePending = false;
    measureGeometry();
  }
  const target = geometryTarget;
  const frameElapsed = scrollFrameAt ? (now - scrollFrameAt) / 1000 : 0.016;
  scrollFrameAt = now;
  const scrollAlpha =
    frameElapsed < 0.004
      ? 0
      : 1 - Math.exp(-Math.min(0.05, Math.max(0.008, frameElapsed)) / GEOMETRY_TAU);
  let alpha = 0;
  if (!shouldAnimate) {
    geometryLastFrame = 0;
    if (inputTargetHeight > 0) inputHeight = inputTargetHeight;
    geometryWidth = target.outerW;
    geometryHeight = target.outerH;
  } else {
    const elapsed = geometryLastFrame ? (now - geometryLastFrame) / 1000 : 0.016;
    geometryLastFrame = now;
    // A same-frame content update must only refresh target/scroll, not advance the spring twice.
    alpha =
      elapsed < 0.004 ? 0 : 1 - Math.exp(-Math.min(0.05, Math.max(0.008, elapsed)) / GEOMETRY_TAU);
    if (alpha && inputTargetHeight > 0 && inputHeight !== inputTargetHeight) {
      inputHeight = approachValue(inputHeight, inputTargetHeight, alpha, 0.5);
    }
    // Width is eased too so collapsing and expanding don't jump sideways; height follows the same spring.
    if (!geometryWidth) geometryWidth = target.outerW;
    if (alpha) geometryWidth = approachValue(geometryWidth, target.outerW, alpha, 0.5);
    if (!geometryHeight) geometryHeight = target.outerH;
    // Attachments/footer growth must never be clipped by the panel edge.
    if (geometryHeight < target.minH) geometryHeight = target.minH;
    if (alpha) geometryHeight = approachValue(geometryHeight, target.outerH, alpha, 0.5);
    if (geometryHeight < target.minH) geometryHeight = target.minH;
  }
  const inputPending =
    inputTargetHeight > 0 && Math.abs(inputHeight - inputTargetHeight) > 0.25;
  const running =
    shouldAnimate &&
    (inputPending ||
      Math.abs(geometryWidth - target.outerW) > 0.25 ||
      Math.abs(geometryHeight - target.outerH) > 0.5);
  if (shouldAnimate && !running) {
    geometryWidth = target.outerW;
    geometryHeight = target.outerH;
    geometryLastFrame = 0;
  }
  // Reads happen before writes so a frame never mixes layout invalidation with measurement.
  const scrollTopBefore = content.hidden ? 0 : content.scrollTop;
  const revealHidden = pendingRevealHidden();
  if (inputHeight > 0) {
    const inputH = `${inputHeight.toFixed(2)}px`;
    if (geometryLastInputH !== inputH) {
      geometryLastInputH = inputH;
      input.style.height = inputH;
    }
  }
  const panelW = `${Math.max(1, geometryWidth - 20).toFixed(2)}px`;
  const panelH = `${Math.max(1, geometryHeight - 20).toFixed(2)}px`;
  if (geometryLastPanelW !== panelW) {
    geometryLastPanelW = panelW;
    panel.style.width = panelW;
  }
  if (geometryLastPanelH !== panelH) {
    geometryLastPanelH = panelH;
    panel.style.height = panelH;
  }
  geometryAnimating = running;
  const topGrow =
    panel.classList.contains('top-anchor') && target.outerH < window.innerHeight;
  if (target.expanded && stickToBottom && !(topGrow && running)) {
    stepAutoScroll(now, immediate, scrollTopBefore, scrollAlpha, revealHidden);
  } else {
    scrollPending = false;
  }
  reportGeometry(target.expanded, target.outerW, target.outerH, running);
  if (running || geometryMeasurePending || scrollPending || revealHidden > 0.01) {
    heightRaf = requestAnimationFrame(geometryFrame);
  } else {
    scrollFrameAt = 0;
  }
}

function flushGeometryNow() {
  if (heightRaf) {
    cancelAnimationFrame(heightRaf);
    heightRaf = 0;
  }
  geometryImmediate = false;
  geometryMeasurePending = true;
  geometryFrame(performance.now());
}

function syncHeight(immediate = false) {
  if (!immediate) {
    scheduleHeight();
    return;
  }
  if (heightRaf) {
    cancelAnimationFrame(heightRaf);
    heightRaf = 0;
  }
  geometryImmediate = true;
  geometryMeasurePending = true;
  geometryFrame(performance.now());
}

window.addEventListener('resize', () => syncHeight(true));

// Content growth is measured once per frame via ResizeObserver instead of
// reading scrollHeight inside every geometry animation frame.
let contentResizeObserver = null;
const observedSizeEls = new Set();

function observeSize(el) {
  if (!el || !contentResizeObserver || observedSizeEls.has(el)) return;
  observedSizeEls.add(el);
  contentResizeObserver.observe(el);
}

function resetObservedSizes() {
  if (contentResizeObserver) {
    for (const el of observedSizeEls) contentResizeObserver.unobserve(el);
  }
  observedSizeEls.clear();
  observeSize(bar);
  observeSize(attachmentsEl);
  observeSize(attachErrorEl);
}

function appendContent(el) {
  content.append(el);
  observeSize(el);
  return el;
}

if (typeof ResizeObserver === 'function') {
  contentResizeObserver = new ResizeObserver(() => scheduleHeight());
  resetObservedSizes();
}

let lastProtected = false;
let closeArmed = false;
let closeTimer = 0;
let flashToastTimer = 0;

// Levels are cumulative: 2 — input/voice, 3 — generation, 4 — finished answer.
function isProtected() {
  if (closeProtection <= 1) return false;
  if (
    recognition !== null ||
    (input.value.trim() !== '' && calcFor(input.value) === null) ||
    pendingAttachments.some((att) => !att.autoContext)
  ) {
    return true;
  }
  if (closeProtection >= 3 && busy) return true;
  if (closeProtection >= 4 && !busy && Boolean(answerEl && (answerText || reasoningText))) {
    return true;
  }
  return false;
}

function syncProtected() {
  const on = isProtected();
  if (!on) disarmClose();
  if (on === lastProtected) return;
  lastProtected = on;
  invoke('set_protected', { on }).catch(() => {});
}

function disarmClose() {
  clearTimeout(closeTimer);
  if (!closeArmed) return;
  closeArmed = false;
  invoke('hide_toast').catch(() => {});
}

function closeNow() {
  disarmClose();
  invoke('hide_window').catch(() => {});
}

function showToastMessage(key) {
  clearTimeout(flashToastTimer);
  invoke('show_toast', { message: key }).catch(() => {});
  flashToastTimer = setTimeout(() => {
    if (!closeArmed) invoke('hide_toast').catch(() => {});
  }, CONFIRM_MS);
}

// While protected the first request only arms closing; repeating any close
// action within CONFIRM_MS closes.
function requestClose() {
  if (!isProtected() || closeArmed) {
    closeNow();
    return;
  }
  closeArmed = true;
  clearTimeout(flashToastTimer);
  invoke('show_toast', { message: 'toast.close_confirm' }).catch(() => {});
  clearTimeout(closeTimer);
  closeTimer = setTimeout(disarmClose, CONFIRM_MS);
}

function scheduleHeight() {
  geometryMeasurePending = true;
  if (heightRaf) return;
  heightRaf = requestAnimationFrame(geometryFrame);
}

function clearAnswerState() {
  hideSourcePopover();
  clearTimeout(highlightRefreshTimer);
  highlightRefreshTimer = 0;
  highlightLastRunAt = 0;
  answerEl = null;
  answerBody = null;
  answerActions = null;
  answerText = '';
  answerRenderedText = '';
  answerCommitEnd = 0;
  reasoningText = '';
  reasoningRenderedText = '';
  statusText = '';
  thoughtsEl = null;
  thoughtsToggle = null;
  thoughtsLabel = null;
  thoughtsBody = null;
  thoughtsText = null;
  thoughtsOpen = false;
  thoughtsStick = true;
  sources = [];
  searchActive = false;
  searchLogText = '';
  searchRenderedText = '';
  searchOpen = false;
  searchStick = true;
  webSearchEl = null;
  searchToggleEl = null;
  searchLabelEl = null;
  searchBodyEl = null;
  searchLogEl = null;
  searchLogTextEl = null;
  webSearchResultsEl = null;
  webSearchHeadTitle = null;
  webSearchCountEl = null;
  sourceChipsEl = null;
  searchChipsKey = '';
}

function normalizeSources(payload) {
  if (!Array.isArray(payload)) return [];
  const out = [];
  const seen = new Set();
  for (const item of payload) {
    if (!item || typeof item.url !== 'string') continue;
    const url = item.url.trim();
    if (!/^https?:\/\//i.test(url) || seen.has(url)) continue;
    seen.add(url);
    out.push({
      url,
      title: typeof item.title === 'string' ? item.title.trim() : '',
      snippet: typeof item.snippet === 'string' ? item.snippet.trim() : '',
    });
    if (out.length >= 20) break;
  }
  return out;
}

function sourceDomain(url) {
  try {
    const host = new URL(url).hostname.replace(/^www\./i, '');
    return host.includes('vertexaisearch.cloud.google.com') ? '' : host;
  } catch {
    return '';
  }
}

function ensureWebSearch() {
  if (webSearchEl) return;
  const el = document.createElement('div');
  el.className = 'web-search';
  el.hidden = true;
  el.innerHTML =
    `<button class="thoughts-toggle web-search-toggle" type="button" aria-expanded="false"><span class="web-search-icon" aria-hidden="true">${SEARCH_ICON}</span><span class="thoughts-label web-search-label"></span>${THOUGHTS_CHEVRON}</button>` +
    `<div class="thoughts-body web-search-log" hidden><div class="thoughts-text web-search-log-text"></div><div class="web-search-results" hidden><div class="web-search-head"><span class="web-search-head-icon" aria-hidden="true">${SEARCH_ICON}</span><span class="web-search-head-title"></span><span class="web-search-count"></span></div><div class="web-search-chips"></div></div></div>`;
  const toggle = el.querySelector('.web-search-toggle');
  const body = el.querySelector('.web-search-log');
  const log = el.querySelector('.web-search-log-text');
  toggle.addEventListener('click', () => {
    const open = !el.classList.contains('open');
    el.classList.toggle('open', open);
    toggle.setAttribute('aria-expanded', String(open));
    revealChatBlock(body, open);
    if (answerEl === el.parentElement) {
      searchOpen = open;
      if (open && busy) {
        searchStick = true;
        log.scrollTop = log.scrollHeight;
      }
    }
  });
  let lastTop = 0;
  log.addEventListener('scroll', () => {
    if (log !== searchLogEl) return;
    const gap = log.scrollHeight - log.scrollTop - log.clientHeight;
    if (log.scrollTop < lastTop - 0.5) {
      searchStick = gap <= 1;
    } else if (gap <= 1) {
      searchStick = true;
    } else if (searchStick) {
      log.scrollTop = log.scrollHeight;
    }
    lastTop = log.scrollTop;
  });
  log.addEventListener('wheel', (e) => {
    if (log === searchLogEl && e.deltaY < 0 && log.scrollHeight > log.clientHeight) {
      searchStick = false;
    }
  });
  answerEl.insertBefore(el, answerEl.firstChild);
  webSearchEl = el;
  searchToggleEl = toggle;
  searchLabelEl = el.querySelector('.web-search-label');
  searchBodyEl = body;
  searchLogEl = log;
  searchLogTextEl = log;
  webSearchResultsEl = el.querySelector('.web-search-results');
  webSearchHeadTitle = el.querySelector('.web-search-head-title');
  webSearchCountEl = el.querySelector('.web-search-count');
  sourceChipsEl = el.querySelector('.web-search-chips');
}

function revealChatBlock(el, open) {
  Motion.reveal(el, open, { feature: 'stream', fade: false });
  if (!el || !el._revealAnim) {
    scheduleHeight();
    return;
  }
  const tick = () => {
    flushGeometryNow();
    if (el._revealAnim) requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}

function clipReveal(el, prevHeight, newHeight, slide = false) {
  if (
    !el ||
    !Motion.allows('stream') ||
    Motion.reducedOS() ||
    typeof el.animate !== 'function' ||
    newHeight <= 0 ||
    newHeight <= prevHeight + 0.5
  ) {
    return;
  }
  let carry = 0;
  let slideFrom = slide ? 4 : 0;
  const old = el._streamReveal;
  if (old) {
    let linear = 0;
    if (old.playState === 'finished') linear = 1;
    else {
      const time = Number(old.currentTime);
      if (Number.isFinite(time)) {
        const duration = el._streamRevealDuration || 340;
        linear = Math.min(1, Math.max(0, time / duration));
      }
    }
    const progress = linear >= 1 ? 1 : flightEase(linear);
    carry = (el._streamRevealHidden || 0) * (1 - progress);
    if (el._streamRevealSlide) slideFrom = Math.max(slideFrom, 4 * (1 - progress));
    try {
      old.cancel();
    } catch {}
    el._streamReveal = null;
  }
  const hidden = Math.max(0, newHeight - prevHeight) + carry;
  if (hidden <= 0.5) return;
  const animateTransform = slide || slideFrom > 0.01;
  const frames = animateTransform
    ? [
        {
          clipPath: `inset(0px 0px ${hidden}px 0px)`,
          transform: `translateY(${slideFrom}px)`,
        },
        { clipPath: 'inset(0px 0px 0px 0px)', transform: 'translateY(0px)' },
      ]
    : [
        { clipPath: `inset(0px 0px ${hidden}px 0px)` },
        { clipPath: 'inset(0px 0px 0px 0px)' },
      ];
  // Matches the geometry spring's visible pace (tau 0.06 s) with this easing.
  const duration = Motion.state.level >= 3 ? 420 : 340;
  const anim = el.animate(frames, {
    duration,
    easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
  });
  el._streamReveal = anim;
  el._streamRevealHidden = hidden;
  el._streamRevealSlide = animateTransform;
  el._streamRevealDuration = duration;
  const clear = () => {
    if (el._streamReveal !== anim) return;
    el._streamReveal = null;
    el._streamRevealHidden = 0;
    el._streamRevealSlide = false;
  };
  anim.onfinish = clear;
  anim.oncancel = clear;
}

// Reveals new/grown lines by clipping their container (no text opacity fades).
function setStreamText(el, text) {
  if (!el) return;
  const value = text || '';
  const prev = typeof el._streamText === 'string' ? el._streamText : '';
  if (prev === value) return;
  const grew = prev && value.startsWith(prev);
  const prevHeight = typeof el._streamHeight === 'number' ? el._streamHeight : 0;
  el._streamText = value;
  el.textContent = value;
  const height = el.getBoundingClientRect().height;
  el._streamHeight = height;
  if (!Motion.allows('stream')) return;
  if (grew && prevHeight > 0 && height > prevHeight + 0.5) clipReveal(el, prevHeight, height, false);
  else if (!prev && value && height > 0) clipReveal(el, 0, height, true);
}

function appendStreamText(parent, text, beforeNode = null) {
  if (!text) return null;
  const node = document.createTextNode(text);
  if (beforeNode) parent.insertBefore(node, beforeNode);
  else parent.appendChild(node);
  return node;
}

function tokenList(parent) {
  const tokens = [];
  for (const node of [...parent.childNodes]) {
    if (node.nodeType === 3) {
      const last = tokens[tokens.length - 1];
      if (last && last.type === 'text') {
        last.nodes.push(node);
        last.text += node.textContent || '';
      } else {
        tokens.push({ type: 'text', nodes: [node], text: node.textContent || '' });
      }
    } else {
      tokens.push({ type: 'node', node });
    }
  }
  return tokens;
}

function removeToken(token) {
  if (token.type === 'text') token.nodes.forEach((node) => node.remove());
  else token.node.remove();
}

function tokenNextSibling(token) {
  const last = token.type === 'text' ? token.nodes[token.nodes.length - 1] : token.node;
  return last.nextSibling;
}

function syncElementAttributes(oldEl, newEl) {
  for (const attr of [...oldEl.attributes]) {
    if (!newEl.hasAttribute(attr.name)) oldEl.removeAttribute(attr.name);
  }
  for (const attr of [...newEl.attributes]) oldEl.setAttribute(attr.name, attr.value);
}

function morphAnswerChildren(oldParent, newParent) {
  const oldTokens = tokenList(oldParent);
  const newTokens = tokenList(newParent);
  const max = Math.max(oldTokens.length, newTokens.length);
  for (let i = 0; i < max; i++) {
    const oldToken = oldTokens[i];
    const newToken = newTokens[i];
    if (!oldToken && newToken) {
      if (newToken.type === 'text') {
        appendStreamText(oldParent, newToken.text);
      } else {
        oldParent.appendChild(newToken.node.cloneNode(true));
      }
      continue;
    }
    if (oldToken && !newToken) {
      removeToken(oldToken);
      continue;
    }
    if (oldToken.type === 'text' && newToken.type === 'text') {
      if (oldToken.text === newToken.text) continue;
      if (oldToken.text && newToken.text.startsWith(oldToken.text)) {
        const delta = newToken.text.slice(oldToken.text.length);
        const lastNode = oldToken.nodes[oldToken.nodes.length - 1];
        appendStreamText(oldParent, delta, lastNode.nextSibling);
      } else {
        const ref = tokenNextSibling(oldToken);
        removeToken(oldToken);
        appendStreamText(oldParent, newToken.text, ref);
      }
      continue;
    }
    const ref = tokenNextSibling(oldToken);
    if (oldToken.type === 'node' && newToken.type === 'node') {
      const oldNode = oldToken.node;
      const newNode = newToken.node;
      if (
        oldNode.nodeType === 1 &&
        newNode.nodeType === 1 &&
        oldNode.tagName === newNode.tagName
      ) {
        if (oldNode.classList.contains('code-block') && newNode.classList.contains('code-block')) {
          syncCodeBlock(oldNode, newNode);
          continue;
        }
        syncElementAttributes(oldNode, newNode);
        morphAnswerChildren(oldNode, newNode);
        continue;
      }
      if (oldNode.nodeType === newNode.nodeType && oldNode.nodeType !== 1) {
        if (oldNode.data === newNode.data) continue;
        oldNode.data = newNode.data;
        continue;
      }
      const clone = newNode.cloneNode(true);
      oldParent.insertBefore(clone, oldNode);
      oldNode.remove();
      continue;
    }
    removeToken(oldToken);
    if (newToken.type === 'text') {
      appendStreamText(oldParent, newToken.text, ref);
    } else {
      oldParent.insertBefore(newToken.node.cloneNode(true), ref);
    }
  }
}

function renderWebSearch() {
  if (!answerEl) return;
  if (!searchActive && !searchLogText && !sources.length) {
    if (webSearchEl) webSearchEl.hidden = true;
    return;
  }
  ensureWebSearch();
  webSearchEl.hidden = false;
  webSearchEl.classList.toggle('open', searchOpen);
  searchToggleEl.setAttribute('aria-expanded', String(searchOpen));
  searchToggleEl.classList.toggle('active', searchActive);
  searchLabelEl.textContent = searchActive
    ? t('main.web_search_searching')
    : t('main.web_search_log_label');
  searchLabelEl.classList.toggle('shimmer', searchActive);
  Motion.reveal(searchBodyEl, searchOpen, { feature: 'stream', fade: false });
  setStreamText(searchLogTextEl, searchRenderedText);
  if (searchOpen && busy && searchStick) searchLogEl.scrollTop = searchLogEl.scrollHeight;
  const showSources = sources.length > 0;
  webSearchResultsEl.hidden = !showSources;
  if (!showSources) {
    searchChipsKey = '';
    return;
  }
  webSearchHeadTitle.textContent = t('main.web_search_sources');
  webSearchCountEl.textContent = String(sources.length);
  const chipsKey = sources.map((source) => `${source.url}\n${source.title}\n${source.snippet}`).join('\n');
  if (chipsKey === searchChipsKey) return;
  searchChipsKey = chipsKey;
  sourceChipsEl.replaceChildren();
  sources.forEach((source, index) => {
    const domain = sourceDomain(source.url);
    const chip = document.createElement('a');
    chip.className = 'source-chip';
    chip.dataset.sourceIndex = String(index);
    chip.href = source.url;
    chip.rel = 'noreferrer';
    chip.style.setProperty('--chip-i', String(index));
    const icon = document.createElement('span');
    icon.className = 'source-chip-icon';
    icon.setAttribute('aria-hidden', 'true');
    icon.innerHTML = SOURCE_ICON;
    const text = document.createElement('span');
    text.className = 'source-chip-text';
    const title = document.createElement('span');
    title.className = 'source-chip-title';
    title.textContent = source.title || domain || source.url;
    text.append(title);
    if (domain) {
      const host = document.createElement('span');
      host.className = 'source-chip-domain';
      host.textContent = domain;
      text.append(host);
    }
    chip.append(icon, text);
    sourceChipsEl.append(chip);
  });
}

function ensureThoughts() {
  if (thoughtsEl) return;
  const el = document.createElement('div');
  el.className = 'thoughts';
  el.innerHTML = `<button class="thoughts-toggle" type="button" aria-expanded="false"><span class="thoughts-label"></span>${THOUGHTS_CHEVRON}</button><div class="thoughts-body" hidden><div class="thoughts-text"></div></div>`;
  const toggle = el.querySelector('.thoughts-toggle');
  const body = el.querySelector('.thoughts-body');
  // Each answer toggles its own block: earlier turns must keep working after a follow-up.
  toggle.addEventListener('click', () => {
    const open = !el.classList.contains('open');
    el.classList.toggle('open', open);
    toggle.setAttribute('aria-expanded', String(open));
    revealChatBlock(body, open);
    if (answerEl === el.parentElement) {
      thoughtsOpen = open;
      if (open && busy) {
        thoughtsStick = true;
        body.scrollTop = body.scrollHeight;
      }
    }
  });
  let lastTop = 0;
  body.addEventListener('scroll', () => {
    if (body !== thoughtsBody) return;
    const gap = body.scrollHeight - body.scrollTop - body.clientHeight;
    if (body.scrollTop < lastTop - 0.5) {
      thoughtsStick = gap <= 1;
    } else if (gap <= 1) {
      thoughtsStick = true;
    } else if (thoughtsStick) {
      body.scrollTop = body.scrollHeight;
    }
    lastTop = body.scrollTop;
  });
  body.addEventListener('wheel', (e) => {
    if (body === thoughtsBody && e.deltaY < 0 && body.scrollHeight > body.clientHeight) {
      thoughtsStick = false;
    }
  });
  answerEl.insertBefore(el, answerBody);
  thoughtsEl = el;
  thoughtsToggle = toggle;
  thoughtsLabel = el.querySelector('.thoughts-label');
  thoughtsBody = body;
  thoughtsText = el.querySelector('.thoughts-text');
}

function revealAnswerBlocks() {
  const animate = Motion.allows('stream') && !Motion.reducedOS();
  const pending = [];
  for (const el of answerBody.children) {
    const text = el.textContent || '';
    const seen = el._streamSeenText;
    const prevHeight = el._streamSeenHeight || 0;
    const height = el.getBoundingClientRect().height;
    el._streamSeenText = text;
    el._streamSeenHeight = height;
    if (!animate || height <= 0) continue;
    if (seen === undefined) pending.push([el, 0, height]);
    else if (seen !== text && height > prevHeight + 0.5) pending.push([el, prevHeight, height]);
  }
  for (const [el, prevHeight, height] of pending) {
    clipReveal(el, prevHeight, height, prevHeight === 0);
  }
}

function renderAnswer() {
  if (renderRaf) return;
  renderRaf = requestAnimationFrame(() => {
    renderRaf = 0;
    if (!answerEl) return;
    if (answerCommitEnd > answerRenderedText.length) {
      const from = answerRenderedText.length;
      const end = streamCommitStep(answerText, from, answerCommitEnd);
      if (end > from) {
        answerRenderedText = answerText.slice(0, Math.min(end, answerCommitEnd));
      }
      if (answerCommitEnd > answerRenderedText.length) renderAnswer();
      if (answerCommitEnd < answerRenderedText.length) answerCommitEnd = answerRenderedText.length;
    }

    // Thoughts stay in the chat after the answer; while waiting for the first
    // token the header itself pulses instead of showing a separate status line.
    const showThoughts = Boolean(reasoningText || (busy && statusText));
    if (showThoughts) ensureThoughts();
    if (thoughtsEl) {
      thoughtsEl.hidden = !showThoughts;
      if (showThoughts) {
        const thinking = busy && !answerRenderedText;
        thoughtsLabel.textContent = thinking ? t('main.thoughts_thinking') : t('main.thoughts_label');
        thoughtsLabel.classList.toggle('shimmer', thinking);
        thoughtsToggle.setAttribute('aria-expanded', String(thoughtsOpen));
        thoughtsEl.classList.toggle('open', thoughtsOpen);
        setStreamText(thoughtsText, reasoningRenderedText || statusText);
        Motion.reveal(thoughtsBody, thoughtsOpen, { feature: 'stream', fade: false });
        if (thoughtsOpen && busy && thoughtsStick) thoughtsBody.scrollTop = thoughtsBody.scrollHeight;
      }
    }

    renderWebSearch();
    const rendered = answerRenderedText;
    const template = document.createElement('template');
    template.innerHTML = rendered ? md(rendered) : '';
    const nextContent = template.content;
    if (rendered) {
      markCitationLinks(nextContent);
      enhanceCode(nextContent);
    }
    morphAnswerChildren(answerBody, nextContent);
    answerBody.hidden = !rendered;
    revealAnswerBlocks();
    let hasDirtyCode = false;
    if (rendered) {
      answerBody.querySelectorAll('.code-block pre > code').forEach((codeEl) => {
        if (ensureCodeState(codeEl).dirty) hasDirtyCode = true;
      });
    }
    if (hasDirtyCode) {
      if (busy) scheduleHighlight();
      else runCodeHighlight();
    }
    if (sourcePopover && !sourcePopover.hidden && !answerBody.querySelector(SOURCE_POPOVER_SELECTOR)) {
      hideSourcePopover();
    }
    answerEl._raw = answerText;
    if (answerActions) answerActions.hidden = busy || !rendered;
    if (busy) {
      if (!pingEl.isConnected) answerEl.append(pingEl);
    } else {
      pingEl.remove();
    }
    flushGeometryNow();
  });
}

function flushStreamText() {
  answerRenderedText = answerText;
  answerCommitEnd = answerRenderedText.length;
  reasoningRenderedText = reasoningText;
  searchRenderedText = searchLogText;
}

function setBusy(value) {
  if (!value) flushStreamText();
  busy = value;
  sendBtn.innerHTML = value ? STOP_ICON : SEND_ICON;
  sendBtn.title = value ? t('main.stop') : t('main.send');
  sendBtn.classList.toggle('stop', value);
  syncProtected();
  renderAnswer();
}

function showError(message) {
  const el = document.createElement('div');
  el.className = 'error';
  el.textContent = message;
  content.hidden = false;
  appendContent(el);
  scheduleHeight();
}

function cancelPromptFlight() {
  if (!promptFlight) return;
  const state = promptFlight;
  promptFlight = null;
  if (state.frame) cancelAnimationFrame(state.frame);
  if (state.ghost) state.ghost.remove();
  if (state.card) {
    state.card.classList.remove('is-flying');
    state.card.classList.remove('flight-done');
    state.card.style.opacity = '';
  }
}

// cubic-bezier(0.22, 1, 0.36, 1)
function flightEase(p) {
  const x1 = 0.22;
  const y1 = 1;
  const x2 = 0.36;
  const y2 = 1;
  let t = p;
  for (let i = 0; i < 6; i++) {
    const x = 3 * (1 - t) * (1 - t) * t * x1 + 3 * (1 - t) * t * t * x2 + t * t * t;
    const dx =
      3 * (1 - t) * (1 - t) * x1 + 6 * (1 - t) * t * (x2 - x1) + 3 * t * t * (1 - x2);
    if (Math.abs(x - p) < 1e-4 || Math.abs(dx) < 1e-6) break;
    t = Math.min(1, Math.max(0, t - (x - p) / dx));
  }
  return 3 * (1 - t) * (1 - t) * t * y1 + 3 * (1 - t) * t * t * y2 + t * t * t;
}

function boxEdges(el) {
  const cs = getComputedStyle(el);
  const n = (value) => parseFloat(value) || 0;
  return {
    paddingTop: n(cs.paddingTop),
    paddingRight: n(cs.paddingRight),
    paddingBottom: n(cs.paddingBottom),
    paddingLeft: n(cs.paddingLeft),
    borderTop: n(cs.borderTopWidth),
    borderRight: n(cs.borderRightWidth),
    borderBottom: n(cs.borderBottomWidth),
    borderLeft: n(cs.borderLeftWidth),
  };
}

function inputTextLineCount(el, text) {
  if (!text) return 0;
  const lineHeight = parseFloat(getComputedStyle(el).lineHeight) || 24;
  return Math.max(1, Math.round(el.scrollHeight / lineHeight));
}

function textLineCount(el) {
  const range = document.createRange();
  const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
  const tops = [];
  let node;
  while ((node = walker.nextNode())) {
    if (!node.nodeValue.trim()) continue;
    range.selectNodeContents(node);
    for (const rect of range.getClientRects()) {
      if (rect.width <= 0 || rect.height <= 0) continue;
      const top = Math.round(rect.top * 2) / 2;
      if (!tops.some((seen) => Math.abs(seen - top) < 1)) tops.push(top);
    }
  }
  return tops.length;
}

// Measures the final chip at the expanded width/height derived from the current
// settings without disturbing the geometry spring that is already running.
function measurePromptFlightTarget(card, fromLines) {
  const geo = themeWindowGeometry();
  const canvasW = Math.max(1, window.innerWidth);
  const canvasH = Math.max(1, window.innerHeight);
  const wantedW = Math.min(
    geo.expanded_max_width,
    Math.max(geo.expanded_min_width, geo.expanded_width),
  );
  const outerW = Math.min(canvasW, wantedW);
  const prevPanelW = panel.style.width;
  const prevPanelH = panel.style.height;
  const prevInputH = input.style.height;
  const prevScrollTop = content.scrollTop;
  panel.style.width = `${Math.max(1, outerW - 20)}px`;
  panel.style.height = `${Math.max(1, canvasH - 20)}px`;
  input.style.height = `${Math.max(1, inputTargetHeight)}px`;
  const barHeight = bar.offsetHeight;
  const scrollHeight = content.scrollHeight;
  const desiredHeight = scrollHeight + barHeight + 2 + 20;
  const contentMin = contentMinViewportHeight();
  const minH = Math.min(
    canvasH,
    Math.max(geo.min_height, barHeight + 2 + 20 + contentMin),
  );
  const outerH = Math.min(canvasH, Math.max(minH, desiredHeight));
  panel.style.height = `${Math.max(1, outerH - 20)}px`;
  if (stickToBottom) {
    content.scrollTop = Math.max(0, content.scrollHeight - content.clientHeight);
  }
  const toRect = card.getBoundingClientRect();
  const lines = textLineCount(card);
  const overflows =
    card.scrollWidth > card.clientWidth + 0.5 ||
    card.scrollHeight > card.clientHeight + 0.5;
  const fromBox = boxEdges(input);
  const toBox = boxEdges(card);
  panel.style.width = prevPanelW;
  panel.style.height = prevPanelH;
  input.style.height = prevInputH;
  content.scrollTop = prevScrollTop;
  return {
    toRect: {
      left: toRect.left,
      top: toRect.top,
      width: toRect.width,
      height: toRect.height,
    },
    crossfade: overflows || lines > 1 || lines !== fromLines,
    fromBox,
    toBox,
  };
}

function flightCrossfade(p) {
  const start = 0.7;
  if (p <= start) return 0;
  const t = Math.min(1, (p - start) / (1 - start));
  return t * t * (3 - 2 * t);
}

function lerp(a, b, t) {
  return a + (b - a) * t;
}

// FLIP flight: a portal clone morphs from the captured input rect to the chip
// using live layout geometry (never scaling text horizontally). It waits on
// the input rect (inside the current window region) until SetWindowRgn has
// covered the expanded panel; the final 30% crossfades when wrapping changes
// or the text is longer than a single chip line.
function flyPromptToCard(fromRect, card, target) {
  if (!Motion.allows('geometry')) return;
  if (
    !fromRect.width ||
    !fromRect.height ||
    !target.toRect.width ||
    !target.toRect.height
  ) {
    return;
  }
  cancelPromptFlight();
  const duration = Motion.state.level >= 3 ? 280 : 240;
  const fromW = Math.max(1, fromRect.width);
  const fromH = Math.max(1, fromRect.height);
  const ghost = card.cloneNode(true);
  ghost.className = 'prompt prompt-flight';
  ghost.setAttribute('aria-hidden', 'true');
  const state = { frame: 0, ghost, card, started: 0 };
  promptFlight = state;
  card.classList.add('is-flying');
  const fromBox = target.fromBox;
  const toBox = target.toBox;

  const placeGhost = (toRect, p) => {
    const e = flightEase(p);
    const x = lerp(fromRect.left, toRect.left, e);
    const y = lerp(fromRect.top, toRect.top, e);
    const w = lerp(fromW, toRect.width, e);
    const h = lerp(fromH, toRect.height, e);
    ghost.style.width = `${w.toFixed(2)}px`;
    ghost.style.height = `${h.toFixed(2)}px`;
    ghost.style.padding = `${lerp(fromBox.paddingTop, toBox.paddingTop, e).toFixed(2)}px ${lerp(fromBox.paddingRight, toBox.paddingRight, e).toFixed(2)}px ${lerp(fromBox.paddingBottom, toBox.paddingBottom, e).toFixed(2)}px ${lerp(fromBox.paddingLeft, toBox.paddingLeft, e).toFixed(2)}px`;
    ghost.style.borderWidth = `${lerp(fromBox.borderTop, toBox.borderTop, e).toFixed(2)}px ${lerp(fromBox.borderRight, toBox.borderRight, e).toFixed(2)}px ${lerp(fromBox.borderBottom, toBox.borderBottom, e).toFixed(2)}px ${lerp(fromBox.borderLeft, toBox.borderLeft, e).toFixed(2)}px`;
    ghost.style.transform = `translate3d(${x.toFixed(2)}px, ${y.toFixed(2)}px, 0)`;
    const cross = target.crossfade ? flightCrossfade(p) : 0;
    ghost.style.opacity = (1 - cross).toFixed(3);
    return cross;
  };

  const finish = () => {
    if (promptFlight !== state) return;
    promptFlight = null;
    if (state.frame) cancelAnimationFrame(state.frame);
    ghost.remove();
    card.classList.remove('is-flying');
    card.style.opacity = '';
    card.classList.add('flight-done');
  };

  const tick = (now) => {
    if (promptFlight !== state) return;
    const toRect = card.getBoundingClientRect();
    if (!toRect.width || !toRect.height || !card.isConnected) {
      finish();
      return;
    }
    const p = Math.min(1, Math.max(0, (now - state.started) / duration));
    const cross = placeGhost(toRect, p);
    if (target.crossfade && cross > 0) {
      if (card.classList.contains('is-flying')) card.classList.remove('is-flying');
      card.style.opacity = cross.toFixed(3);
    }
    if (p >= 1) {
      finish();
      return;
    }
    state.frame = requestAnimationFrame(tick);
  };

  const begin = () => {
    if (promptFlight !== state) return;
    if (!card.isConnected) {
      cancelPromptFlight();
      return;
    }
    state.started = performance.now();
    state.frame = requestAnimationFrame(tick);
  };

  // Position before appending so the clone never paints at the origin. It
  // waits on the input rect until SetWindowRgn covers the expanded panel.
  placeGhost(target.toRect, 0);
  document.body.append(ghost);
  afterGeometryReport().then(begin);
}

async function send() {
  const text = input.value.trim();
  const contextAttachments = pendingAttachments.filter((att) => att.kind === 'context');
  const files = pendingAttachments
    .filter((att) => att.kind !== 'context')
    .map((att) => ({
      kind: att.kind,
      mime: att.mime,
      name: att.name,
      size: att.size,
      data: att.data,
      autoContext: att.autoContext === true,
      isScreenshot: att.isScreenshot === true,
    }));
  const selectedText = contextAttachments
    .filter((att) => att.contextType === 'selected' && att.text)
    .map((att) => att.text)
    .join('\n');
  const windowContext = contextAttachments.find((att) => att.contextType === 'window');
  const contextText = formatContextBlock(
    {
      selectedText,
      windowTitle: windowContext?.windowTitle || '',
      processName: windowContext?.processName || '',
    },
    {
      header: t('context.prompt_title'),
      selected: t('context.selected_text'),
      activeWindow: t('context.active_window'),
      windowTitle: t('context.window_title'),
      processName: t('context.process_name'),
    },
  );
  if ((!text && !files.length && !contextText) || busy) return;
  if (text && calcFor(text) !== null) return;
  disarmClose();
  stopListening();
  const inputRect = input.getBoundingClientRect();
  const fromLines = inputTextLineCount(input, text);
  const savedText = input.value;
  const savedAttachments = pendingAttachments.slice();
  input.value = '';
  resizeInput();
  updateCalc();
  clearAttachments();
  stickToBottom = true;
  let userContent;
  if (files.length) {
    userContent = [];
    if (contextText) userContent.push({ type: 'text', text: contextText });
    if (text) userContent.push({ type: 'text', text });
    files.forEach((file) =>
      userContent.push({
        type: file.kind,
        mime: file.mime,
        name: file.name,
        data: file.data,
      }),
    );
  } else {
    userContent = [contextText, text].filter(Boolean).join('\n');
  }
  const userMessage = { role: 'user', content: userContent };
  messages.push(userMessage);

  const card = document.createElement('div');
  card.className = 'prompt';
  if (text) card.classList.add('has-text');
  card.textContent = text;
  card._raw = text;
  if (files.length || contextAttachments.length) {
    const namesEl = document.createElement('div');
    namesEl.className = 'prompt-files';
    contextAttachments.forEach((att) => {
      const label =
        att.contextType === 'selected'
          ? t('main.context_selected_text')
          : t('main.context_active_window');
      const chip = document.createElement('span');
      chip.className = 'prompt-file auto-context context-file';
      chip.title = contextTooltip(att);
      chip.setAttribute('aria-label', label);
      const icon = document.createElement('span');
      icon.className = 'prompt-context-icon';
      icon.setAttribute('aria-hidden', 'true');
      icon.innerHTML = att.contextType === 'selected' ? CONTEXT_SELECTED_ICON : CONTEXT_WINDOW_ICON;
      chip.append(icon);
      namesEl.append(chip);
    });
    files.forEach((file) => {
      if (file.kind === 'image' || file.kind === 'video') {
        namesEl.append(createMediaThumb(file));
        return;
      }
      const chip = document.createElement('span');
      chip.className = 'prompt-file';
      if (file.autoContext) chip.classList.add('auto-context');
      if (file.kind === 'audio') {
        chip.classList.add('previewable');
        chip.tabIndex = 0;
        chip.setAttribute('role', 'button');
        chip.title = t('main.attach_open');
        chip.setAttribute('aria-label', `${t('main.attach_open')}: ${file.name}`);
        const openPreview = () => openAttachmentPreview(file);
        chip.addEventListener('click', openPreview);
        chip.addEventListener('keydown', (e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            openPreview();
          }
        });
      }
      chip.textContent = file.name;
      namesEl.append(chip);
    });
    card.append(namesEl);
  }
  const promptBlock = document.createElement('div');
  promptBlock.className = 'prompt-block';
  promptBlock.append(card);
  if (text) {
    const promptActions = document.createElement('div');
    promptActions.className = 'prompt-actions';
    promptActions.append(
      createCopyButton('prompt-copy', 'main.prompt_copy', 'main.prompt_copy_title'),
    );
    promptBlock.append(promptActions);
  }
  content.hidden = false;
  appendContent(promptBlock);

  clearAnswerState();
  answerEl = document.createElement('div');
  answerEl.className = 'answer';
  answerBody = document.createElement('div');
  answerBody.className = 'answer-body';
  answerActions = document.createElement('div');
  answerActions.className = 'answer-actions';
  answerActions.hidden = true;
  answerActions.append(
    createCopyButton('answer-copy', 'main.answer_copy', 'main.answer_copy_title'),
  );
  answerEl.append(answerBody, answerActions);
  appendContent(answerEl);

  updatePlaceholder();
  setBusy(true);
  // Start the panel/window expansion in the same frame as the message flight.
  flushGeometryNow();
  if (Motion.allows('geometry')) {
    const flightTarget = measurePromptFlightTarget(card, fromLines);
    flyPromptToCard(inputRect, card, flightTarget);
  }

  try {
    pruneHistoryAttachments(messages);
    await invoke('ask', { messages });
  } catch (err) {
    searchActive = false;
    setBusy(false);
    if (messages[messages.length - 1] === userMessage) messages.pop();
    if (!input.value.trim() && savedText) {
      input.value = savedText;
      resizeInput();
      updateCalc();
    }
    if (!pendingAttachments.length && savedAttachments.length) {
      pendingAttachments = savedAttachments;
      renderAttachments();
      syncProtected();
    }
    showError(String(err));
  }
}

function reset(epoch) {
  autoContextEpoch = typeof epoch === 'number' ? epoch : null;
  collapsed = false;
  stopPanelAnim();
  stopListening();
  disarmClose();
  clearTimeout(flashToastTimer);
  geometryArmed = false;
  geometryLastPanelW = '';
  geometryLastPanelH = '';
  geometryLastInputH = '';
  cancelPromptFlight();
  messages = [];
  busy = false;
  clearAttachments();
  setMenuState(null);
  invoke('set_dialog_open', { on: false }).catch(() => {});
  clearAnswerState();
  content.innerHTML = '';
  resetObservedSizes();
  content.hidden = true;
  content.scrollTop = 0;
  input.value = '';
  resizeInput();
  updateCalc();
  stickToBottom = true;
  lastScrollTop = 0;
  updatePlaceholder();
  sendBtn.innerHTML = SEND_ICON;
  sendBtn.title = t('main.send');
  sendBtn.classList.remove('stop');
  cancelSmoothScroll();

  // Reset to the hidden state, then replay the entrance on the next frame
  // (rAF also waits until the window is actually shown).
  panel.classList.remove('closing');
  panel.classList.remove('visible');
  void panel.offsetWidth;
  geometryAnimating = false;
  geometryLastFrame = 0;
  requestAnimationFrame(() => {
    requestAnimationFrame(() => {
      panel.classList.add('visible');
      geometryArmed = true;
    });
  });

  syncSettings();
  syncProtected();
  syncHeight(true);
  requestAnimationFrame(() => {
    geometryArmed = true;
  });
  input.focus();
}

function hideSourcePopover() {
  if (!sourcePopover) return;
  sourcePopover.hidden = true;
  sourcePopover.replaceChildren();
}

function showSourcePopover(anchor) {
  if (!sourcePopover) return;
  const index = Number(anchor.dataset.sourceIndex);
  const source = Number.isInteger(index) ? sources[index] : null;
  if (!source) {
    hideSourcePopover();
    return;
  }
  const domain = sourceDomain(source.url);
  sourcePopover.replaceChildren();
  const head = document.createElement('div');
  head.className = 'source-popover-head';
  const icon = document.createElement('span');
  icon.className = 'source-popover-icon';
  icon.setAttribute('aria-hidden', 'true');
  icon.innerHTML = SOURCE_ICON;
  const title = document.createElement('span');
  title.className = 'source-popover-title';
  title.textContent = source.title || domain || source.url;
  head.append(icon, title);
  sourcePopover.append(head);
  if (domain) {
    const host = document.createElement('div');
    host.className = 'source-popover-domain';
    host.textContent = domain;
    sourcePopover.append(host);
  }
  if (source.snippet) {
    const snippet = document.createElement('p');
    snippet.className = 'source-popover-snippet';
    snippet.textContent = source.snippet;
    sourcePopover.append(snippet);
  }
  const url = document.createElement('div');
  url.className = 'source-popover-url';
  url.textContent = source.url;
  sourcePopover.append(url);
  sourcePopover.hidden = false;
  const rect = anchor.getBoundingClientRect();
  const pop = sourcePopover.getBoundingClientRect();
  const margin = 8;
  let left = rect.left + rect.width / 2 - pop.width / 2;
  left = Math.max(margin, Math.min(left, innerWidth - pop.width - margin));
  let top = rect.bottom + 6;
  if (top + pop.height > innerHeight - margin) top = rect.top - pop.height - 6;
  top = Math.max(margin, top);
  sourcePopover.style.left = `${Math.round(left)}px`;
  sourcePopover.style.top = `${Math.round(top)}px`;
  sourcePopover.style.transformOrigin = `center ${top < rect.top ? 'bottom' : 'top'}`;
}

const SOURCE_POPOVER_SELECTOR = '.source-chip[data-source-index], .citation-link[data-source-index]';
function sourceAnchorFromEvent(e) {
  return e.target instanceof Element ? e.target.closest(SOURCE_POPOVER_SELECTOR) : null;
}

content.addEventListener('mouseover', (e) => {
  const anchor = sourceAnchorFromEvent(e);
  if (anchor) showSourcePopover(anchor);
});
content.addEventListener('mouseout', (e) => {
  const anchor = sourceAnchorFromEvent(e);
  if (!anchor) return;
  const next = e.relatedTarget;
  if (next instanceof Element && next.closest(SOURCE_POPOVER_SELECTOR)) return;
  hideSourcePopover();
});
content.addEventListener('focusin', (e) => {
  const anchor = sourceAnchorFromEvent(e);
  if (anchor) showSourcePopover(anchor);
});
content.addEventListener('focusout', (e) => {
  const anchor = sourceAnchorFromEvent(e);
  if (!anchor) return;
  const next = e.relatedTarget;
  if (next instanceof Element && next.closest(SOURCE_POPOVER_SELECTOR)) return;
  hideSourcePopover();
});
content.addEventListener('scroll', hideSourcePopover, { passive: true });

function stopPanelAnim() {
  clearTimeout(collapseFinishTimer);
  collapseFinishTimer = 0;
  if (!panelAnim) return;
  const anim = panelAnim;
  panelAnim = null;
  try {
    anim.cancel();
  } catch {}
}

function playCollapsePanelAnim() {
  const minimal = Motion.state.level <= 1;
  const ms = minimal ? COLLAPSE_FADE_MS : COLLAPSE_ANIM_MS;
  if (typeof panel.animate !== 'function') return ms;
  const frames = minimal
    ? [{ opacity: 1 }, { opacity: 0 }]
    : [
        { opacity: 1, transform: 'scale(1)' },
        { opacity: 0, transform: 'scale(0.55)' },
      ];
  const anim = panel.animate(frames, {
    duration: ms,
    easing: minimal ? 'ease' : 'cubic-bezier(0.4, 0, 0.2, 1)',
    fill: 'forwards',
  });
  panelAnim = anim;
  return ms;
}

function playExpandPanelAnim() {
  if (typeof panel.animate !== 'function') return;
  const minimal = Motion.state.level <= 1;
  const frames = minimal
    ? [{ opacity: 0 }, { opacity: 1 }]
    : [
        { opacity: 0, transform: 'scale(0.55)' },
        { opacity: 1, transform: 'scale(1)' },
      ];
  const anim = panel.animate(frames, {
    duration: minimal ? EXPAND_FADE_MS : EXPAND_ANIM_MS,
    easing: minimal ? 'ease' : 'cubic-bezier(0.22, 1, 0.36, 1)',
  });
  panelAnim = anim;
  anim.onfinish = () => {
    if (panelAnim === anim) panelAnim = null;
  };
}

function collapseWindow() {
  if (collapsed) return;
  setMenuState(null);
  invoke('collapse_window').catch(() => {});
}

function openLink(e) {
  const link = e.target.closest('a');
  if (!link) return;
  e.preventDefault();
  const url = link.getAttribute('href') || '';
  if (/^(https?:|mailto:)/i.test(url)) {
    if (collapseOnLink) collapseWindow();
    invoke('plugin:opener|open_url', { url }).catch(() => {});
  }
}

content.addEventListener('click', openLink);
content.addEventListener('auxclick', openLink);
content.addEventListener('click', (e) => {
  const btn = e.target.closest('.copy-btn');
  if (!btn) return;
  if (btn.classList.contains('code-copy')) {
    const code = btn.closest('.code-block')?.querySelector('code');
    if (code) copyText(code.textContent, btn);
  } else if (btn.classList.contains('answer-copy')) {
    const answer = btn.closest('.answer');
    if (answer) copyText(answer._raw || '', btn);
  } else if (btn.classList.contains('prompt-copy')) {
    const prompt = btn.closest('.prompt-block')?.querySelector('.prompt');
    if (prompt) copyText(prompt._raw || '', btn);
  }
});

// Follow the stream only while the user is at the bottom; scrolling up detaches.
content.addEventListener('scroll', () => {
  const top = content.scrollTop;
  const gap = content.scrollHeight - top - content.clientHeight;
  const autoScroll =
    geometryAnimating || scrollPending || performance.now() - lastAutoScrollAt < 180;
  if (gap <= 1) {
    stickToBottom = true;
  } else if (top < lastScrollTop - 0.5) {
    stickToBottom = false;
    cancelSmoothScroll();
  } else if (!autoScroll && stickToBottom) {
    scrollContentToBottom();
  }
  lastScrollTop = top;
});
content.addEventListener('wheel', (e) => {
  if (e.deltaY < 0 && content.scrollHeight > content.clientHeight) {
    stickToBottom = false;
    cancelSmoothScroll();
  }
});

input.addEventListener('input', () => {
  resizeInput();
  updateCalc();
  disarmClose();
  syncProtected();
  scheduleHeight();
});

input.addEventListener('scroll', () => {
  mirror.scrollTop = input.scrollTop;
});

input.addEventListener('paste', (e) => {
  const files = clipboardFiles(e.clipboardData);
  if (!files.length) return;
  e.preventDefault();
  addPastedFiles(files).catch(() => {});
});

attachBtn.addEventListener('click', () => toggleMenu('attach'));
quickBtn.addEventListener('click', () => toggleMenu('quick'));
collapseBtn.addEventListener('click', collapseWindow);
document.addEventListener('pointerdown', (e) => {
  if (!menuOpen) return;
  if (e.target.closest('#attach, #quick')) return;
  setMenuState(null);
  invoke('close_menu').catch(() => {});
});

sendBtn.addEventListener('click', () => {
  if (busy) {
    invoke('cancel').catch(() => {});
    searchActive = false;
    if (!answerText && reasoningText) thoughtsOpen = true;
    setBusy(false);
    return;
  }
  send();
});

input.addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
    e.preventDefault();
    send();
  }
});

window.addEventListener('keydown', (e) => {
  if (recognition && !e.isComposing) {
    if (e.key === ' ') {
      e.preventDefault();
      stopListening();
      input.focus();
      return;
    }
    if (e.key === 'Enter') {
      e.preventDefault();
      stopListening();
      send();
      return;
    }
  }
  if (e.key === 'Escape') {
    e.preventDefault();
    if (menuOpen) {
      setMenuState(null);
      invoke('close_menu').catch(() => {});
      return;
    }
    requestClose();
  }
  if (e.code === 'KeyC' && (e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey) {
    const result = calcFor(input.value);
    if (
      result !== null &&
      document.activeElement === input &&
      input.selectionStart === input.selectionEnd
    ) {
      e.preventDefault();
      copyText(result);
    }
  }
  if (!e.isComposing && !e.repeat) {
    const combo = hotkeyComboFromEvent(e);
    if (combo) {
      if (screenshotHotkeyEnabled && sameHotkey(combo, screenshotHotkey)) {
        e.preventDefault();
        invoke('take_screenshot', { region: null, viaHotkey: true }).catch((err) =>
          showAttachError(String(err)),
        );
      } else if (
        screenshotRegionHotkeyEnabled &&
        sameHotkey(combo, screenshotRegionHotkey)
      ) {
        e.preventDefault();
        invoke('open_screenshot_overlay', { viaHotkey: true }).catch((err) =>
          showAttachError(String(err)),
        );
      }
    }
  }
});

function hotkeyComboFromEvent(e) {
  const key =
    /^Key[A-Z]$/.test(e.code) ? e.code.slice(3) : /^Digit[0-9]$/.test(e.code) ? e.code.slice(5) : e.code;
  if (!key || ['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return '';
  const mods = [];
  if (e.ctrlKey) mods.push('Ctrl');
  if (e.altKey) mods.push('Alt');
  if (e.shiftKey) mods.push('Shift');
  if (e.metaKey) mods.push('Super');
  return [...mods, key].join('+');
}

function sameHotkey(a, b) {
  const normalize = (value) =>
    String(value || '')
      .split('+')
      .map((part) => part.trim().toLowerCase())
      .join('+');
  return Boolean(a) && normalize(a) === normalize(b);
}

listen('ping:confirm', requestClose);

listen('ping:chunk', (event) => {
  answerText += event.payload;
  const wasSearching = searchActive;
  searchActive = false;
  const end = streamCommitEnd(answerText, false);
  if (end > answerCommitEnd) answerCommitEnd = end;
  if (answerCommitEnd > answerRenderedText.length || wasSearching) renderAnswer();
});

listen('ping:reasoning', (event) => {
  reasoningText += event.payload;
  const end = streamCommitEnd(reasoningText, false);
  const committed = end > reasoningRenderedText.length;
  if (committed) reasoningRenderedText = reasoningText.slice(0, end);
  if (committed || !thoughtsEl) renderAnswer();
});

listen('ping:status', (event) => {
  statusText = event.payload;
  renderAnswer();
});

listen('ping:search', (event) => {
  searchActive = Boolean(event.payload && event.payload.active);
  if (!searchActive) searchRenderedText = searchLogText;
  renderAnswer();
});

listen('ping:search_log', (event) => {
  searchLogText += event.payload;
  const end = streamCommitEnd(searchLogText, false);
  const committed = end > searchRenderedText.length;
  if (committed) searchRenderedText = searchLogText.slice(0, end);
  if (committed || !webSearchEl) renderAnswer();
});

listen('ping:sources', (event) => {
  sources = normalizeSources(event.payload);
  renderAnswer();
});

listen('ping:screenshot', (event) => {
  addScreenshotAttachment(event.payload);
});

listen('ping:screenshot-hotkey', (event) => {
  addScreenshotAttachment(event.payload, { hotkey: true });
});

listen('ping:auto-context', async (event) => {
  const payload = event.payload;
  if (!payload || payload.allowed !== true) return;
  const epoch = payload.epoch;
  if (typeof epoch === 'number' && autoContextEpoch !== null && epoch !== autoContextEpoch) return;
  if (payload.selectedText) {
    addContextAttachment({ contextType: 'selected', text: String(payload.selectedText) });
  }
  if (payload.windowTitle || payload.processName) {
    addContextAttachment({
      contextType: 'window',
      windowTitle: String(payload.windowTitle || ''),
      processName: String(payload.processName || ''),
    });
  }
  if (
    typeof payload.screenshot === 'string' &&
    payload.screenshot.startsWith('data:image/png;base64,')
  ) {
    let supported = true;
    try {
      const qs = await invoke('get_quick_settings');
      supported = attachmentSupportedByModel(qs, 'image', 'image/png');
    } catch {}
    if (typeof epoch === 'number' && autoContextEpoch !== null && epoch !== autoContextEpoch) return;
    if (!supported) return;
    addScreenshotAttachment(payload.screenshot, { autoContext: true });
  }
});

listen('ping:menu_state', (event) => {
  setMenuState(event.payload);
});

listen('ping:menu-attachment', (event) => {
  addAttachmentData(event.payload);
});

listen('ping:attach-error', (event) => {
  showAttachError(String(event.payload || ''));
});

listen('ping:done', () => {
  searchActive = false;
  if (!answerText && reasoningText) thoughtsOpen = true;
  setBusy(false);
  renderAnswer();
});

listen('ping:error', (event) => {
  searchActive = false;
  setBusy(false);
  showError(event.payload);
});

listen('ping:reset', (event) => reset(event && event.payload));
listen('ping:settings', syncSettings);

listen('ping:collapsed', (event) => {
  collapsed = true;
  setMenuState(null);
  hideSourcePopover();
  disarmClose();
  stopListening();
  stopPanelAnim();
  panel.classList.remove('closing');
  const payload = event && event.payload && typeof event.payload === 'object' ? event.payload : {};
  if (payload.animate === true) {
    if (Motion.allows('collapse', 1)) {
      const ms = playCollapsePanelAnim();
      collapseFinishTimer = setTimeout(() => {
        collapseFinishTimer = 0;
        invoke('finish_collapse', { token: payload.token }).catch(() => {});
      }, ms);
    } else {
      invoke('finish_collapse', { token: payload.token }).catch(() => {});
    }
  }
});

listen('ping:expanded', (event) => {
  collapsed = false;
  stopPanelAnim();
  panel.classList.remove('closing');
  panel.classList.add('visible');
  const payload = event && event.payload && typeof event.payload === 'object' ? event.payload : {};
  if (payload.animate === true && Motion.allows('collapse', 1)) playExpandPanelAnim();
  input.focus();
  syncHeight(true);
});

listen('ping:closing', (event) => {
  stopListening();
  disarmClose();
  stopPanelAnim();
  clearTimeout(flashToastTimer);
  panel.classList.remove('visible');
  panel.classList.add('closing');
  setTimeout(() => {
    invoke('finish_hide', { token: event.payload }).catch(() => {});
  }, CLOSE_ANIM_MS);
});

const SpeechRecognition = window.SpeechRecognition || window.webkitSpeechRecognition;
let recognition = null;

function setListening(on) {
  micBtn.classList.toggle('listening', on);
  micBtn.innerHTML = on ? STOP_ICON : MIC_ICON;
  micBtn.title = on ? t('main.voice_stop') : t('main.voice');
  invoke('set_listening', { on }).catch(() => {});
  disarmClose();
  syncProtected();
}

function stopListening() {
  if (!recognition) return;
  const rec = recognition;
  recognition = null;
  rec.onresult = rec.onend = rec.onerror = null;
  try {
    rec.stop();
  } catch {}
  setListening(false);
}

function applyVoiceButton() {
  const available = Boolean(SpeechRecognition) && voiceInputOn;
  if (!available) stopListening();
  micBtn.hidden = !available;
}

function startVoiceInput() {
  if (!SpeechRecognition || !voiceInputOn || recognition) return false;
  const base = input.value.trim();
  const rec = new SpeechRecognition();
  rec.lang = voiceLanguage || navigator.language || 'ru-RU';
  rec.interimResults = true;
  rec.continuous = true;
  rec.onresult = (event) => {
    let text = '';
    for (const result of event.results) text += result[0].transcript;
    input.value = (base ? base + ' ' : '') + text.trim();
    resizeInput();
    updateCalc();
    scheduleHeight();
    disarmClose();
  };
  rec.onend = rec.onerror = () => {
    if (recognition !== rec) return;
    recognition = null;
    setListening(false);
    input.focus();
  };
  recognition = rec;
  setListening(true);
  try {
    rec.start();
    return true;
  } catch {
    recognition = null;
    setListening(false);
    return false;
  }
}

if (SpeechRecognition) {
  micBtn.addEventListener('click', () => {
    if (recognition) {
      stopListening();
      input.focus();
      return;
    }
    startVoiceInput();
  });
}

function startVoiceFromHotkey() {
  settingsReady.then(() => {
    if (!SpeechRecognition || !voiceInputOn) {
      showToastMessage('toast.voice_unavailable');
      input.focus();
      return;
    }
    if (recognition) {
      input.focus();
      return;
    }
    if (!startVoiceInput()) showToastMessage('toast.voice_unavailable');
    input.focus();
  });
}

listen('ping:voice_start', startVoiceFromHotkey);

window.addEventListener('focus', () => {
  invoke('set_dialog_open', { on: false }).catch(() => {});
  input.focus();
});

input.focus();
Motion.load().catch(() => {});
syncHeight(true);
syncSettings();
