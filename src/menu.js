const { invoke } = window.__TAURI__.core;
const { emit, listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

const t = I18n.t;
const windowLabel = getCurrentWindow().label;
const isQuick = windowLabel === 'quick_menu';

const attachMenu = document.getElementById('attach-menu');
const quickMenu = document.getElementById('quick-menu');
const fileInput = document.getElementById('file-input');
const quickErrorEl = document.getElementById('quick-error');
const quickProvider = document.getElementById('quick-provider');
const quickModel = document.getElementById('quick-model');
const quickReasoning = document.getElementById('quick-reasoning');
const quickWebSearch = document.getElementById('quick-web-search');
const quickCalculator = document.getElementById('quick-calculator');
const quickVoice = document.getElementById('quick-voice');

const ATTACH_MAX_SIZE = 10 * 1024 * 1024;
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
const ACCEPT_ATTRS = {
  file: Object.keys(FILE_MIMES)
    .map((ext) => `.${ext}`)
    .join(','),
  photo: 'image/*',
  video: 'video/*',
  audio: 'audio/*',
};

let quickState = null;
let sizeRaf = 0;
let refreshFailed = false;

function activeCard() {
  return isQuick ? quickMenu : attachMenu;
}

function closeMenu() {
  invoke('close_menu').catch(() => {});
}

document.addEventListener('pointerdown', (e) => {
  if (e.target instanceof Element && e.target.closest('.ui-select-menu')) return;
  const card = activeCard();
  if (!card || card.hidden || card.contains(e.target)) return;
  closeMenu();
});

window.addEventListener('keydown', (e) => {
  if (e.key !== 'Escape') return;
  e.preventDefault();
  closeMenu();
});

function reportSize() {
  if (sizeRaf) return;
  sizeRaf = requestAnimationFrame(() => {
    sizeRaf = 0;
    const card = activeCard();
    if (!card || card.hidden) return;
    // offsetHeight ignores the pre-ready scale transform, so the window gets the real card size.
    const height = Math.ceil(card.offsetHeight + 32);
    invoke('menu_ready', { width: 320, height })
      .then(() => {
        if (document.body.classList.contains('menu-ready')) return;
        requestAnimationFrame(() => document.body.classList.add('menu-ready'));
      })
      .catch(() => {});
  });
}

function applyLanguage() {
  I18n.apply(document);
  if (!isQuick) updateAttachAvailability();
  else renderQuickMenu();
}

async function refresh() {
  try {
    const qs = await invoke('get_quick_settings');
    if (!qs) return;
    quickState = qs;
    if (isQuick) {
      if (refreshFailed) {
        refreshFailed = false;
        quickErrorEl.textContent = '';
        quickErrorEl.hidden = true;
      }
      renderQuickMenu();
    } else {
      updateAttachAvailability();
    }
    reportSize();
  } catch (err) {
    console.error('Failed to load quick settings:', err);
    refreshFailed = true;
    if (isQuick) {
      quickErrorEl.textContent = String(err);
      quickErrorEl.hidden = false;
      reportSize();
    } else {
      emitAttachError(String(err));
    }
  }
}

// ---------- Attach menu ----------

function activeAttachmentCapabilities() {
  const providers = Array.isArray(quickState?.providers) ? quickState.providers : [];
  const provider = providers.find((p) => p.id === quickState.active_provider) || null;
  const model = provider?.models?.find((m) => m.id === quickState.active_model) || null;
  const caps = model?.capabilities || {};
  const protocol = provider?.protocol || '';
  const image = Boolean(caps.supports_images);
  return {
    file: true,
    image,
    audio: Boolean(caps.supports_audio) && !['anthropic_native', 'cohere_native'].includes(protocol),
    video: Boolean(caps.supports_video) && ['openai_compat', 'gemini_native'].includes(protocol),
    screenshot: image,
  };
}

const ATTACH_ACTION_MAP = {
  file: 'file',
  photo: 'image',
  video: 'video',
  audio: 'audio',
  screen: 'screenshot',
  region: 'screenshot',
};

function updateAttachAvailability() {
  const availability = activeAttachmentCapabilities();
  attachMenu.querySelectorAll('[data-attach]').forEach((btn) => {
    const kind = ATTACH_ACTION_MAP[btn.dataset.attach];
    const enabled = Boolean(kind && availability[kind]);
    btn.disabled = !enabled;
    btn.title = enabled ? '' : t('main.quick_unavailable');
  });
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

function readFileDataUrl(file) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result || ''));
    reader.onerror = () => reject(reader.error || new Error('read failed'));
    reader.readAsDataURL(file);
  });
}

async function emitAttachError(message) {
  try {
    await emit('ping:attach-error', message);
  } catch {}
}

async function pickFile(action) {
  const accept = ACCEPT_ATTRS[action];
  if (!accept) return;
  try {
    await invoke('set_dialog_open', { on: true });
  } catch {}
  fileInput.accept = accept;
  fileInput.value = '';
  fileInput.click();
}

fileInput.addEventListener('change', async () => {
  const file = fileInput.files && fileInput.files[0];
  fileInput.value = '';
  if (!file) return;
  const resolved = resolveAttachmentKind(file);
  if (!resolved) {
    await emitAttachError(t('main.attach_error_type', { name: file.name }));
    invoke('set_dialog_open', { on: false }).catch(() => {});
    return;
  }
  if (file.size > ATTACH_MAX_SIZE) {
    await emitAttachError(
      t('main.attach_error_size', {
        name: file.name,
        max: Math.round(ATTACH_MAX_SIZE / 1048576),
      }),
    );
    invoke('set_dialog_open', { on: false }).catch(() => {});
    return;
  }
  let data;
  try {
    data = await readFileDataUrl(file);
  } catch {
    await emitAttachError(t('main.attach_error_read', { name: file.name }));
    invoke('set_dialog_open', { on: false }).catch(() => {});
    return;
  }
  invoke('set_dialog_open', { on: false }).catch(() => {});
  try {
    await emit('ping:menu-attachment', {
      kind: resolved.kind,
      mime: resolved.mime,
      name: file.name,
      size: file.size,
      data,
    });
  } catch {}
  invoke('close_menu').catch(() => {});
});

fileInput.addEventListener('cancel', () => {
  invoke('set_dialog_open', { on: false }).catch(() => {});
});

attachMenu.addEventListener('click', async (e) => {
  const btn = e.target.closest('[data-attach]');
  if (!btn || btn.disabled) return;
  const action = btn.dataset.attach;
  if (ACCEPT_ATTRS[action]) {
    await pickFile(action);
    return;
  }
  try {
    if (action === 'screen') {
      await invoke('take_screenshot', { region: null, viaHotkey: false });
    } else if (action === 'region') {
      await invoke('open_screenshot_overlay', { viaHotkey: false });
    }
  } catch (err) {
    await emitAttachError(String(err));
  }
});

// ---------- Quick settings menu ----------

function setDisabledTitle(el, disabled) {
  const target = el.closest('.quick-field, .quick-switch') || el;
  if (disabled) target.setAttribute('data-tooltip', t('main.quick_unavailable'));
  else {
    target.removeAttribute('data-tooltip');
    target.removeAttribute('title');
  }
}

function reasoningLevelsFor(model) {
  const all = ['off', 'disabled', 'low', 'medium', 'high'];
  const meta = Array.isArray(model?.capabilities?.reasoning_levels)
    ? model.capabilities.reasoning_levels
    : [];
  const supported = all.filter((level) => level === 'off' || meta.includes(level));
  return meta.length ? supported : all;
}

function renderQuickMenu() {
  if (!quickState) return;
  const providers = Array.isArray(quickState.providers) ? quickState.providers : [];
  const activeProvider =
    providers.find((p) => p.id === quickState.active_provider) || providers[0] || null;
  quickProvider.replaceChildren();
  ['main', 'gateway', 'direct', 'local', 'custom'].forEach((cat) => {
    const items = providers.filter((p) => p.category === cat);
    if (!items.length) return;
    const group = document.createElement('optgroup');
    group.label = t(`settings.providers.category.${cat}`);
    items.forEach((p) => {
      const option = document.createElement('option');
      option.value = p.id;
      option.textContent = p.name;
      group.append(option);
    });
    quickProvider.append(group);
  });
  if (activeProvider) quickProvider.value = activeProvider.id;

  const models = (activeProvider?.models || []).filter((m) => m.enabled && m.visible);
  quickModel.replaceChildren();
  const placeholder = document.createElement('option');
  placeholder.value = '';
  placeholder.textContent = models.length
    ? t('main.quick_model_placeholder')
    : t('main.quick_no_models');
  quickModel.append(placeholder);
  models.forEach((m) => {
    const option = document.createElement('option');
    option.value = m.id;
    const name = m.alias || m.catalog_name || m.id;
    option.textContent = name === m.id ? m.id : `${name} — ${m.id}`;
    quickModel.append(option);
  });
  const activeModel = models.find((m) => m.id === quickState.active_model) || null;
  quickModel.value = activeModel ? activeModel.id : '';
  quickModel.disabled = models.length === 0;

  const levels = reasoningLevelsFor(activeModel);
  quickReasoning.replaceChildren();
  levels.forEach((level) => {
    const option = document.createElement('option');
    option.value = level;
    option.textContent = t(`settings.providers.reasoning.${level}`);
    quickReasoning.append(option);
  });
  const caps = activeModel?.capabilities || {};
  const reasoningOn = Boolean(activeModel && caps.supports_reasoning);
  quickReasoning.value =
    reasoningOn && levels.includes(activeModel.reasoning_level)
      ? activeModel.reasoning_level
      : 'off';
  quickReasoning.disabled = !reasoningOn;
  setDisabledTitle(quickReasoning, !reasoningOn);

  const webSearchOn = Boolean(activeModel && caps.supports_web_search);
  quickWebSearch.checked = quickState.global_web_search === true && webSearchOn;
  quickWebSearch.disabled = !webSearchOn;
  setDisabledTitle(quickWebSearch, !webSearchOn);

  quickCalculator.checked = quickState.calculator !== false;
  quickVoice.checked = quickState.voice_input !== false;
  const voiceSupported = Boolean(window.SpeechRecognition || window.webkitSpeechRecognition);
  quickVoice.disabled = !voiceSupported;
  setDisabledTitle(quickVoice, !voiceSupported);
  reportSize();
}

async function quickInvoke(command, args) {
  quickErrorEl.textContent = '';
  quickErrorEl.hidden = true;
  try {
    await invoke(command, args);
  } catch (err) {
    quickErrorEl.textContent = String(err);
    quickErrorEl.hidden = false;
  }
  await refresh();
  reportSize();
}

if (isQuick) {
  quickProvider.addEventListener('change', () => {
    if (!quickState) return;
    const provider = (quickState.providers || []).find((p) => p.id === quickProvider.value);
    const nextModel = (provider?.models || []).find((m) => m.enabled && m.visible);
    quickInvoke('set_active_model', {
      providerId: quickProvider.value,
      modelId: nextModel ? nextModel.id : '',
    });
  });
  quickModel.addEventListener('change', () => {
    if (!quickState) return;
    quickInvoke('set_active_model', {
      providerId: quickState.active_provider,
      modelId: quickModel.value,
    });
  });
  quickReasoning.addEventListener('change', () => {
    if (!quickState || !quickState.active_model) return;
    quickInvoke('update_model', {
      providerId: quickState.active_provider,
      modelId: quickState.active_model,
      update: { reasoning_level: quickReasoning.value },
    });
  });
  quickWebSearch.addEventListener('change', () => {
    if (!quickState || quickWebSearch.disabled) return;
    quickInvoke('set_provider_options', {
      autoDetect: quickState.auto_detect === true,
      globalWebSearch: quickWebSearch.checked,
    });
  });
  [quickCalculator, quickVoice].forEach((toggle) => {
    toggle.addEventListener('change', () => {
      if (!quickState) return;
      quickInvoke('set_input', {
        calculator: quickCalculator.checked,
        voiceInput: quickVoice.checked,
        voiceLanguage: quickState.voice_language || '',
      });
    });
  });
}

// ---------- Bootstrap ----------

async function init() {
  try {
    await Theme.load();
  } catch {}
  try {
    await Motion.load();
  } catch {}
  try {
    await I18n.load();
  } catch {}
  I18n.apply(document);
  if (isQuick) {
    quickMenu.hidden = false;
  } else {
    attachMenu.hidden = false;
  }
  await refresh();
  reportSize();
  listen('ping:settings', async () => {
    try {
      await I18n.load();
    } catch {}
    I18n.apply(document);
    try {
      await Theme.load();
    } catch {}
    await refresh();
    reportSize();
  }).catch(() => {});
  listen('ping:menu-show', () => {
    document.body.classList.remove('menu-ready');
    reportSize();
  }).catch(() => {});
}

init().catch((err) => console.error('Failed to initialize menu:', err));
