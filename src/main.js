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
const attachMenu = document.getElementById('attach-menu');
const quickMenu = document.getElementById('quick-menu');
const fileInput = document.getElementById('file-input');
const attachmentsEl = document.getElementById('attachments');
const attachErrorEl = document.getElementById('attach-error');
const quickProvider = document.getElementById('quick-provider');
const quickModel = document.getElementById('quick-model');
const quickReasoning = document.getElementById('quick-reasoning');
const quickWebSearch = document.getElementById('quick-web-search');
const quickCalculator = document.getElementById('quick-calculator');
const quickVoice = document.getElementById('quick-voice');
const quickErrorEl = document.getElementById('quick-error');
const MIC_ICON = micBtn.innerHTML;
const CLOSE_ANIM_MS = 150;
const CONFIRM_MS = 2500;
const ATTACH_MAX_FILES = 8;
const ATTACH_MAX_SIZE = 10 * 1024 * 1024;
const ATTACH_MAX_TOTAL = 20 * 1024 * 1024;
const ATTACH_HISTORY_BUDGET = 24 * 1024 * 1024;
const ATTACH_FILE_MIMES = {
  pdf: 'application/pdf',
  txt: 'text/plain',
  md: 'text/markdown',
  csv: 'text/csv',
  json: 'application/json',
  doc: 'application/msword',
  docx: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
  xls: 'application/vnd.ms-excel',
  xlsx: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  ppt: 'application/vnd.ms-powerpoint',
  pptx: 'application/vnd.openxmlformats-officedocument.presentationml.presentation',
};

const SEND_ICON =
  '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 19V5"/><path d="M5 12l7-7 7 7"/></svg>';
const STOP_ICON =
  '<svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><rect x="5" y="5" width="14" height="14" rx="2"/></svg>';
const COPY_ICON =
  '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>';

const t = I18n.t;
const TOP_POSITIONS = new Set(['center-above', 'top-center', 'top-left', 'top-right']);

let calculatorOn = true;
let voiceInputOn = true;
let voiceLanguage = '';
let closeProtection = 3;
let pendingAttachments = [];
let attachSeq = 0;
let quickState = null;
let quickOpen = false;
let attachOpen = false;
let dialogOpen = false;

async function setDialogOpen(open) {
  if (dialogOpen === open) return;
  dialogOpen = open;
  try {
    await invoke('set_dialog_open', { on: open });
  } catch {}
}

function updatePlaceholder() {
  input.placeholder = t(messages.length ? 'main.placeholder_followup' : 'main.placeholder_idle');
}

function applyLanguage() {
  updatePlaceholder();
  sendBtn.title = busy ? t('main.stop') : t('main.send');
  micBtn.title = recognition ? t('main.voice_stop') : t('main.voice');
  document.querySelectorAll('.code-copy').forEach((btn) => {
    btn.title = t('main.code_copy_title');
    const label = btn.querySelector('span');
    if (label && !btn.classList.contains('copied')) label.textContent = t('main.code_copy');
  });
  document.querySelectorAll('.answer-copy').forEach((btn) => {
    btn.title = t('main.answer_copy_title');
  });
  attachBtn.title = t('main.attach');
  quickBtn.title = t('main.quick_settings');
  I18n.apply(attachMenu);
  I18n.apply(quickMenu);
  renderAttachments();
  renderQuickSettings();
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
      resizeInput();
      scheduleHeight();
    })
    .catch(() => {});
}

function syncSettings() {
  invoke('get_settings')
    .then((settings) => {
      panel.classList.toggle('top-anchor', TOP_POSITIONS.has(settings.position));
      calculatorOn = settings.calculator !== false;
      voiceInputOn = settings.voice_input !== false;
      voiceLanguage = settings.voice_language || '';
      closeProtection = Math.min(4, Math.max(1, Number(settings.close_protection) || 3));
      updateCalc();
      applyVoiceButton();
      syncProtected();
      return Promise.all([refreshLanguage(), refreshTheme()]);
    })
    .catch(() => {});
  refreshQuickSettings();
}

function formatBytes(size) {
  if (size >= 1048576) return `${(size / 1048576).toFixed(1)} MB`;
  if (size >= 1024) return `${Math.round(size / 1024)} KB`;
  return `${size} B`;
}

function resolveAttachmentKind(file) {
  const type = String(file.type || '').toLowerCase();
  if (type.startsWith('image/')) return { kind: 'image', mime: type };
  if (type.startsWith('video/')) return { kind: 'video', mime: type };
  if (type.startsWith('audio/')) return { kind: 'audio', mime: type };
  const ext = String(file.name || '').split('.').pop().toLowerCase();
  const byExt = ATTACH_FILE_MIMES[ext];
  const fileMimes = new Set(Object.values(ATTACH_FILE_MIMES));
  if (type && fileMimes.has(type)) return { kind: 'file', mime: type };
  if (byExt) return { kind: 'file', mime: byExt };
  return null;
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
  showAttachError('');
  renderAttachments();
}

function renderAttachments() {
  if (!attachmentsEl) return;
  attachmentsEl.replaceChildren();
  attachmentsEl.hidden = pendingAttachments.length === 0;
  pendingAttachments.forEach((att) => {
    let el;
    if (att.kind === 'image' || att.kind === 'video') {
      el = document.createElement('div');
      el.className = 'attachment-thumb';
      const media = document.createElement(att.kind === 'image' ? 'img' : 'video');
      media.src = att.previewUrl;
      if (att.kind === 'image') {
        media.alt = att.name;
      } else {
        media.muted = true;
        media.playsInline = true;
        media.preload = 'metadata';
      }
      el.append(media);
    } else {
      el = document.createElement('div');
      el.className = 'attachment-chip';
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
    removeBtn.textContent = '×';
    removeBtn.addEventListener('click', () => removeAttachment(att.id));
    el.append(removeBtn);
    attachmentsEl.append(el);
  });
  scheduleHeight();
}

function readFileDataUrl(file) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result || ''));
    reader.onerror = () => reject(reader.error || new Error('read failed'));
    reader.readAsDataURL(file);
  });
}

async function addFiles(fileList) {
  const files = [...fileList];
  if (!files.length) return;
  showAttachError('');
  for (const file of files) {
    if (pendingAttachments.length >= ATTACH_MAX_FILES) {
      showAttachError(t('main.attach_error_count', { max: ATTACH_MAX_FILES }));
      break;
    }
    const resolved = resolveAttachmentKind(file);
    if (!resolved) {
      showAttachError(t('main.attach_error_type', { name: file.name }));
      continue;
    }
    if (file.size > ATTACH_MAX_SIZE) {
      showAttachError(
        t('main.attach_error_size', {
          name: file.name,
          max: Math.round(ATTACH_MAX_SIZE / 1048576),
        }),
      );
      continue;
    }
    const total = pendingAttachments.reduce((sum, att) => sum + att.size, 0) + file.size;
    if (total > ATTACH_MAX_TOTAL) {
      showAttachError(
        t('main.attach_error_total', { max: Math.round(ATTACH_MAX_TOTAL / 1048576) }),
      );
      break;
    }
    let data;
    try {
      data = await readFileDataUrl(file);
    } catch {
      showAttachError(t('main.attach_error_read', { name: file.name }));
      continue;
    }
    const previewUrl =
      resolved.kind === 'image' || resolved.kind === 'video'
        ? URL.createObjectURL(file)
        : '';
    pendingAttachments.push({
      id: ++attachSeq,
      kind: resolved.kind,
      mime: resolved.mime,
      name: file.name,
      size: file.size,
      data,
      previewUrl,
    });
  }
  renderAttachments();
  disarmClose();
  syncProtected();
}

function screenshotName() {
  const now = new Date();
  const pad = (value) => String(value).padStart(2, '0');
  return `screenshot-${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}-${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}.png`;
}

async function addScreenshot(dataUrl) {
  if (typeof dataUrl !== 'string' || !dataUrl.startsWith('data:image/png;base64,')) return;
  showAttachError('');
  if (pendingAttachments.length >= ATTACH_MAX_FILES) {
    showAttachError(t('main.attach_error_count', { max: ATTACH_MAX_FILES }));
    return;
  }
  const size = Math.floor(((dataUrl.length - dataUrl.indexOf(',') - 1) * 3) / 4);
  if (size > ATTACH_MAX_SIZE) {
    showAttachError(t('main.attach_error_size', { name: 'Screenshot', max: Math.round(ATTACH_MAX_SIZE / 1048576) }));
    return;
  }
  const total = pendingAttachments.reduce((sum, att) => sum + att.size, 0) + size;
  if (total > ATTACH_MAX_TOTAL) {
    showAttachError(t('main.attach_error_total', { max: Math.round(ATTACH_MAX_TOTAL / 1048576) }));
    return;
  }
  pendingAttachments.push({
    id: ++attachSeq,
    kind: 'image',
    mime: 'image/png',
    name: screenshotName(),
    size,
    data: dataUrl,
    previewUrl: dataUrl,
  });
  renderAttachments();
  disarmClose();
  syncProtected();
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

function refreshQuickSettings() {
  return invoke('get_quick_settings')
    .then((qs) => {
      if (!qs) return;
      quickState = qs;
      calculatorOn = qs.calculator !== false;
      voiceInputOn = qs.voice_input !== false;
      voiceLanguage = qs.voice_language || '';
      renderQuickSettings();
      updateCalc();
      applyVoiceButton();
    })
    .catch(() => {});
}

function renderQuickSettings() {
  if (!quickState || !quickMenu) return;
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

  const levels = ['off', 'low', 'medium', 'high'];
  quickReasoning.replaceChildren();
  levels.forEach((level) => {
    const option = document.createElement('option');
    option.value = level;
    option.textContent = t(`settings.providers.reasoning.${level}`);
    quickReasoning.append(option);
  });
  const reasoningOn = Boolean(
    activeModel && activeModel.capabilities && activeModel.capabilities.supports_reasoning,
  );
  quickReasoning.value =
    reasoningOn && levels.includes(activeModel.reasoning_level)
      ? activeModel.reasoning_level
      : 'off';
  quickReasoning.disabled = !reasoningOn;

  quickWebSearch.checked = quickState.global_web_search === true;
  quickCalculator.checked = quickState.calculator !== false;
  quickVoice.checked = quickState.voice_input !== false;
  quickVoice.disabled = !(window.SpeechRecognition || window.webkitSpeechRecognition);
}

function setQuickOpen(open) {
  quickOpen = open;
  if (open) setAttachOpen(false);
  quickMenu.hidden = !open;
  quickBtn.classList.toggle('active', open);
  quickBtn.setAttribute('aria-expanded', String(open));
  if (open) refreshQuickSettings();
  scheduleHeight();
}

function setAttachOpen(open) {
  attachOpen = open;
  if (open) setQuickOpen(false);
  attachMenu.hidden = !open;
  attachBtn.classList.toggle('active', open);
  attachBtn.setAttribute('aria-expanded', String(open));
  scheduleHeight();
}

function closeMenus() {
  if (attachOpen) setAttachOpen(false);
  if (quickOpen) setQuickOpen(false);
}

async function openFilePicker(accept) {
  setAttachOpen(false);
  await setDialogOpen(true);
  fileInput.accept = accept;
  fileInput.value = '';
  fileInput.click();
  // Fallback when the native picker never opens or its focus events are missed.
  setTimeout(() => {
    if (dialogOpen && document.hasFocus()) setDialogOpen(false);
  }, 800);
}

async function takeScreenshot() {
  closeMenus();
  try {
    await invoke('take_screenshot', { region: null });
  } catch (err) {
    showAttachError(String(err));
  }
}

async function openScreenshotOverlay() {
  closeMenus();
  try {
    await invoke('open_screenshot_overlay');
  } catch (err) {
    showAttachError(String(err));
  }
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
  await refreshQuickSettings();
  scheduleHeight();
}

const pingEl = document.createElement('span');
pingEl.className = 'ping';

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
let reasoningText = '';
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
let searchOpen = false;
let searchStick = true;
let webSearchEl = null;
let searchToggleEl = null;
let searchLabelEl = null;
let searchLogEl = null;
let searchLogTextEl = null;
let webSearchResultsEl = null;
let webSearchHeadTitle = null;
let webSearchCountEl = null;
let sourceChipsEl = null;
let heightRaf = 0;
let renderRaf = 0;
let lastExpanded = null;
let stickToBottom = true;
let lastScrollTop = 0;
const MAX_INPUT_H = 120;

function resizeInput() {
  input.style.height = 'auto';
  input.style.height = Math.min(input.scrollHeight, MAX_INPUT_H) + 'px';
}

// Minimal recursive-descent arithmetic evaluator (no eval): + - * / % ^ ** × ÷, parentheses.
function evaluateExpression(src) {
  const s = src.replace(/×/g, '*').replace(/÷/g, '/');
  let i = 0;
  const fail = () => {
    throw new Error('invalid expression');
  };
  const skip = () => {
    while (i < s.length && /\s/.test(s[i])) i++;
  };
  function primary() {
    skip();
    if (s[i] === '(') {
      i++;
      const v = expr();
      skip();
      if (s[i] !== ')') fail();
      i++;
      return v;
    }
    const m = /^(?:\d+(?:[.,]\d*)?|[.,]\d+)/.exec(s.slice(i));
    if (!m) fail();
    i += m[0].length;
    return Number(m[0].replace(',', '.'));
  }
  function power() {
    const base = primary();
    skip();
    if (s[i] === '^' || (s[i] === '*' && s[i + 1] === '*')) {
      i += s[i] === '^' ? 1 : 2;
      return Math.pow(base, unary());
    }
    return base;
  }
  function unary() {
    skip();
    if (s[i] === '+') {
      i++;
      return unary();
    }
    if (s[i] === '-') {
      i++;
      return -unary();
    }
    return power();
  }
  function term() {
    let v = unary();
    for (;;) {
      skip();
      const c = s[i];
      if (c === '*' || c === '/' || c === '%') {
        i++;
        const r = unary();
        v = c === '*' ? v * r : c === '/' ? v / r : v % r;
      } else return v;
    }
  }
  function expr() {
    let v = term();
    for (;;) {
      skip();
      const c = s[i];
      if (c === '+') {
        i++;
        v += term();
      } else if (c === '-') {
        i++;
        v -= term();
      } else return v;
    }
  }
  try {
    const v = expr();
    skip();
    if (i !== s.length || !Number.isFinite(v)) return null;
    const rounded = Number(v.toPrecision(12));
    const str = String(Object.is(rounded, -0) ? 0 : rounded);
    return src.includes(',') ? str.replace('.', ',') : str;
  } catch {
    return null;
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
const md = (src) => DOMPurify.sanitize(marked.parse(src), SANITIZE_OPTS);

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

function enhanceCode(root) {
  root.querySelectorAll('pre > code').forEach((codeEl) => {
    const pre = codeEl.parentElement;
    const raw = codeEl.textContent.replace(/\n$/, '');
    const cls = [...codeEl.classList].find((c) => c.startsWith('language-'));
    const fence = cls ? cls.slice('language-'.length).toLowerCase() : '';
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
    codeEl.textContent = raw;
    if (html !== null) {
      codeEl.innerHTML = DOMPurify.sanitize(html, SANITIZE_OPTS);
      codeEl.classList.add('hljs');
    }

    const block = document.createElement('div');
    block.className = 'code-block';
    const head = document.createElement('div');
    head.className = 'code-head';
    const label = document.createElement('span');
    label.className = 'code-lang';
    label.textContent = langName;
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'copy-btn code-copy';
    btn.title = t('main.code_copy_title');
    btn.innerHTML = COPY_ICON;
    const btnText = document.createElement('span');
    btnText.textContent = t('main.code_copy');
    btn.append(btnText);
    head.append(label, btn);
    pre.replaceWith(block);
    block.append(head, pre);
  });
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
  const label = btn.querySelector('span');
  if (!btn.dataset.label && label) btn.dataset.label = label.textContent;
  btn.classList.add('copied');
  if (label) label.textContent = t('main.copied');
  clearTimeout(btn._copyTimer);
  btn._copyTimer = setTimeout(() => {
    btn.classList.remove('copied');
    if (label) label.textContent = t('main.code_copy');
  }, 1500);
}

function syncHeight() {
  const expanded = !content.hidden;
  const height = (expanded ? content.scrollHeight : 0) + bar.offsetHeight + 2;
  if (expanded !== lastExpanded) {
    lastExpanded = expanded;
    invoke('set_height', { height, expanded })
      .then(() => scheduleHeight())
      .catch(() => {});
  } else {
    invoke('set_height', { height, expanded }).catch(() => {});
  }
  if (expanded && stickToBottom) content.scrollTop = content.scrollHeight;
}

let lastProtected = false;
let closeArmed = false;
let closeTimer = 0;

// Levels are cumulative: 2 — input/voice, 3 — generation, 4 — finished answer.
function isProtected() {
  if (closeProtection <= 1) return false;
  if (
    recognition !== null ||
    (input.value.trim() !== '' && calcFor(input.value) === null) ||
    pendingAttachments.length > 0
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

// While protected the first request only arms closing; repeating any close
// action within CONFIRM_MS closes.
function requestClose() {
  if (!isProtected() || closeArmed) {
    closeNow();
    return;
  }
  closeArmed = true;
  invoke('show_toast').catch(() => {});
  clearTimeout(closeTimer);
  closeTimer = setTimeout(disarmClose, CONFIRM_MS);
}

function scheduleHeight() {
  if (heightRaf) return;
  heightRaf = requestAnimationFrame(() => {
    heightRaf = 0;
    syncHeight();
  });
}

function clearAnswerState() {
  answerEl = null;
  answerBody = null;
  answerActions = null;
  answerText = '';
  reasoningText = '';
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
  searchOpen = false;
  searchStick = true;
  webSearchEl = null;
  searchToggleEl = null;
  searchLabelEl = null;
  searchLogEl = null;
  searchLogTextEl = null;
  webSearchResultsEl = null;
  webSearchHeadTitle = null;
  webSearchCountEl = null;
  sourceChipsEl = null;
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
    out.push({ url, title: typeof item.title === 'string' ? item.title.trim() : '' });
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
  toggle.addEventListener('click', () => {
    const open = !el.classList.contains('open');
    el.classList.toggle('open', open);
    toggle.setAttribute('aria-expanded', String(open));
    body.hidden = !open;
    if (answerEl === el.parentElement) {
      searchOpen = open;
      if (open && busy) {
        searchStick = true;
        body.scrollTop = body.scrollHeight;
      }
    }
    scheduleHeight();
  });
  let lastTop = 0;
  body.addEventListener('scroll', () => {
    if (body !== searchLogEl) return;
    const gap = body.scrollHeight - body.scrollTop - body.clientHeight;
    if (body.scrollTop < lastTop - 0.5) {
      searchStick = gap <= 1;
    } else if (gap <= 1) {
      searchStick = true;
    } else if (searchStick) {
      body.scrollTop = body.scrollHeight;
    }
    lastTop = body.scrollTop;
  });
  body.addEventListener('wheel', (e) => {
    if (body === searchLogEl && e.deltaY < 0 && body.scrollHeight > body.clientHeight) {
      searchStick = false;
    }
  });
  answerEl.insertBefore(el, answerEl.firstChild);
  webSearchEl = el;
  searchToggleEl = toggle;
  searchLabelEl = el.querySelector('.web-search-label');
  searchLogEl = body;
  searchLogTextEl = el.querySelector('.web-search-log-text');
  webSearchResultsEl = el.querySelector('.web-search-results');
  webSearchHeadTitle = el.querySelector('.web-search-head-title');
  webSearchCountEl = el.querySelector('.web-search-count');
  sourceChipsEl = el.querySelector('.web-search-chips');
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
  searchLogEl.hidden = !searchOpen;
  searchLogTextEl.textContent = searchLogText;
  if (searchOpen && busy && searchStick) searchLogEl.scrollTop = searchLogEl.scrollHeight;
  const showSources = sources.length > 0;
  webSearchResultsEl.hidden = !showSources;
  if (!showSources) return;
  webSearchHeadTitle.textContent = t('main.web_search_sources');
  webSearchCountEl.textContent = String(sources.length);
  sourceChipsEl.replaceChildren();
  sources.forEach((source) => {
    const domain = sourceDomain(source.url);
    const chip = document.createElement('a');
    chip.className = 'source-chip';
    chip.href = source.url;
    chip.rel = 'noreferrer';
    chip.title = source.title ? `${source.title} — ${source.url}` : source.url;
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
    body.hidden = !open;
    if (answerEl === el.parentElement) {
      thoughtsOpen = open;
      if (open && busy) {
        thoughtsStick = true;
        body.scrollTop = body.scrollHeight;
      }
    }
    scheduleHeight();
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

function renderAnswer() {
  if (renderRaf) return;
  renderRaf = requestAnimationFrame(() => {
    renderRaf = 0;
    if (!answerEl) return;

    // Thoughts stay in the chat after the answer; while waiting for the first
    // token the header itself shimmers instead of showing a separate status line.
    const showThoughts = Boolean(reasoningText || (busy && statusText));
    if (showThoughts) ensureThoughts();
    if (thoughtsEl) {
      thoughtsEl.hidden = !showThoughts;
      if (showThoughts) {
        const thinking = busy && !answerText;
        thoughtsLabel.textContent = thinking ? t('main.thoughts_thinking') : t('main.thoughts_label');
        thoughtsLabel.classList.toggle('shimmer', thinking);
        thoughtsToggle.setAttribute('aria-expanded', String(thoughtsOpen));
        thoughtsEl.classList.toggle('open', thoughtsOpen);
        thoughtsText.textContent = reasoningText || statusText;
        thoughtsBody.hidden = !thoughtsOpen;
        if (thoughtsOpen && busy && thoughtsStick) thoughtsBody.scrollTop = thoughtsBody.scrollHeight;
      }
    }

    renderWebSearch();
    answerBody.innerHTML = answerText ? md(answerText) : '';
    answerBody.hidden = !answerText;
    if (answerText) enhanceCode(answerBody);
    answerEl._raw = answerText;
    if (answerActions) answerActions.hidden = busy || !answerText;
    if (busy) {
      if (!pingEl.isConnected) answerEl.append(pingEl);
    } else {
      pingEl.remove();
    }
    scheduleHeight();
  });
}

function setBusy(value) {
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
  content.append(el);
  scheduleHeight();
}

async function send() {
  const text = input.value.trim();
  const files = pendingAttachments.map((att) => ({
    kind: att.kind,
    mime: att.mime,
    name: att.name,
    size: att.size,
    data: att.data,
  }));
  if ((!text && !files.length) || busy) return;
  if (text && calcFor(text) !== null) return;
  disarmClose();
  stopListening();
  input.value = '';
  resizeInput();
  updateCalc();
  clearAttachments();
  stickToBottom = true;
  let userContent = text;
  if (files.length) {
    userContent = [];
    if (text) userContent.push({ type: 'text', text });
    files.forEach((file) =>
      userContent.push({
        type: file.kind,
        mime: file.mime,
        name: file.name,
        data: file.data,
      }),
    );
  }
  messages.push({ role: 'user', content: userContent });

  const card = document.createElement('div');
  card.className = 'prompt';
  card.textContent = text;
  if (files.length) {
    const namesEl = document.createElement('div');
    namesEl.className = 'prompt-files';
    files.forEach((file) => {
      const chip = document.createElement('span');
      chip.className = 'prompt-file';
      chip.textContent = file.name;
      namesEl.append(chip);
    });
    card.append(namesEl);
  }
  content.hidden = false;
  content.append(card);

  clearAnswerState();
  answerEl = document.createElement('div');
  answerEl.className = 'answer';
  answerBody = document.createElement('div');
  answerBody.className = 'answer-body';
  answerActions = document.createElement('div');
  answerActions.className = 'answer-actions';
  answerActions.hidden = true;
  answerActions.innerHTML = `<button class="copy-btn answer-copy" type="button">${COPY_ICON}</button>`;
  answerActions.querySelector('.answer-copy').title = t('main.answer_copy_title');
  answerEl.append(answerBody, answerActions);
  content.append(answerEl);

  updatePlaceholder();
  setBusy(true);
  scheduleHeight();

  try {
    pruneHistoryAttachments(messages);
    await invoke('ask', { messages });
  } catch (err) {
    searchActive = false;
    setBusy(false);
    showError(String(err));
  }
}

function reset() {
  stopListening();
  disarmClose();
  messages = [];
  busy = false;
  clearAttachments();
  closeMenus();
  dialogOpen = false;
  invoke('set_dialog_open', { on: false }).catch(() => {});
  clearAnswerState();
  content.innerHTML = '';
  content.hidden = true;
  input.value = '';
  resizeInput();
  updateCalc();
  stickToBottom = true;
  lastScrollTop = 0;
  updatePlaceholder();
  sendBtn.innerHTML = SEND_ICON;
  sendBtn.title = t('main.send');
  sendBtn.classList.remove('stop');

  // Jump to the hidden state without animating, then fade in on the next frame
  // (rAF also waits until the window is actually shown).
  panel.classList.add('no-anim');
  panel.classList.remove('visible');
  void panel.offsetWidth;
  panel.classList.remove('no-anim');
  requestAnimationFrame(() => panel.classList.add('visible'));

  syncSettings();
  syncProtected();
  syncHeight();
  input.focus();
}

function openLink(e) {
  const link = e.target.closest('a');
  if (!link) return;
  e.preventDefault();
  const url = link.getAttribute('href') || '';
  if (/^(https?:|mailto:)/i.test(url)) invoke('plugin:opener|open_url', { url }).catch(() => {});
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
  }
});

// Follow the stream only while the user is at the bottom; scrolling up detaches.
content.addEventListener('scroll', () => {
  const gap = content.scrollHeight - content.scrollTop - content.clientHeight;
  if (content.scrollTop < lastScrollTop - 0.5) {
    stickToBottom = gap <= 1;
  } else if (gap <= 1) {
    stickToBottom = true;
  } else if (stickToBottom) {
    content.scrollTop = content.scrollHeight;
  }
  lastScrollTop = content.scrollTop;
});
content.addEventListener('wheel', (e) => {
  if (e.deltaY < 0 && content.scrollHeight > content.clientHeight) stickToBottom = false;
});
new ResizeObserver(() => {
  if (stickToBottom && !content.hidden) content.scrollTop = content.scrollHeight;
}).observe(content);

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

attachBtn.addEventListener('click', () => setAttachOpen(!attachOpen));
quickBtn.addEventListener('click', () => setQuickOpen(!quickOpen));
document.getElementById('attach-file').addEventListener('click', () =>
  openFilePicker('.pdf,.txt,.md,.csv,.json,.doc,.docx,.xls,.xlsx,.ppt,.pptx'),
);
document.getElementById('attach-photo').addEventListener('click', () => openFilePicker('image/*'));
document.getElementById('attach-video').addEventListener('click', () => openFilePicker('video/*'));
document.getElementById('attach-audio').addEventListener('click', () => openFilePicker('audio/*'));
document.getElementById('attach-screen').addEventListener('click', takeScreenshot);
document.getElementById('attach-region').addEventListener('click', openScreenshotOverlay);
fileInput.addEventListener('change', () => {
  const files = fileInput.files ? [...fileInput.files] : [];
  fileInput.value = '';
  setDialogOpen(false);
  addFiles(files);
});
fileInput.addEventListener('cancel', () => setDialogOpen(false));
document.addEventListener('pointerdown', (e) => {
  if (!attachOpen && !quickOpen) return;
  if (e.target.closest('#attach-menu, #quick-menu, #attach, #quick')) return;
  closeMenus();
});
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
  if (!quickState) return;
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
      voiceLanguage: quickState.voice_language || voiceLanguage || '',
    });
  });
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
    if (quickOpen || attachOpen) {
      closeMenus();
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
});

listen('ping:confirm', requestClose);

listen('ping:chunk', (event) => {
  answerText += event.payload;
  searchActive = false;
  renderAnswer();
});

listen('ping:reasoning', (event) => {
  reasoningText += event.payload;
  renderAnswer();
});

listen('ping:status', (event) => {
  statusText = event.payload;
  renderAnswer();
});

listen('ping:search', (event) => {
  searchActive = Boolean(event.payload && event.payload.active);
  renderAnswer();
});

listen('ping:search_log', (event) => {
  searchLogText += event.payload;
  renderAnswer();
});

listen('ping:sources', (event) => {
  sources = normalizeSources(event.payload);
  renderAnswer();
});

listen('ping:screenshot', (event) => {
  addScreenshot(event.payload);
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

listen('ping:reset', reset);
listen('ping:settings', syncSettings);
listen('ping:theme', (event) => {
  Theme.apply(event.payload);
  resizeInput();
  scheduleHeight();
});

listen('ping:closing', (event) => {
  stopListening();
  disarmClose();
  panel.classList.remove('visible');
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

if (SpeechRecognition) {
  micBtn.addEventListener('click', () => {
    if (recognition) {
      stopListening();
      input.focus();
      return;
    }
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
    } catch {
      recognition = null;
      setListening(false);
    }
  });
}

window.addEventListener('focus', () => {
  if (dialogOpen) setDialogOpen(false);
  input.focus();
});

input.focus();
syncHeight();
refreshLanguage();
refreshTheme();
