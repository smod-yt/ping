const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;
const { listen } = window.__TAURI__.event;

const t = I18n.t;

const STEPS = ['welcome', 'language', 'provider', 'window', 'placement', 'appearance', 'done'];
const REASONING_LEVELS = ['off', 'disabled', 'low', 'medium', 'high'];
const POSITION_VALUES = [
  'top-left',
  'top-center',
  'top-right',
  'center-above',
  'center-below',
  'bottom-left',
  'bottom-center',
  'bottom-right',
];
const PROVIDER_CATEGORY_ORDER = ['main', 'gateway', 'direct', 'local', 'custom'];
const PROVIDER_PROTOCOLS = [
  'openai_compat',
  'openai_responses',
  'anthropic_native',
  'gemini_native',
  'cohere_native',
];
const THEME_NAME_KEYS = {
  orange: 'settings.theme.builtin_orange',
  ocean: 'settings.theme.builtin_ocean',
  violet: 'settings.theme.builtin_violet',
  amber: 'settings.theme.builtin_amber',
  mono: 'settings.theme.builtin_mono',
};

const track = document.getElementById('ob-track');
const slides = [...document.querySelectorAll('.ob-slide')];
const dots = document.getElementById('ob-dots');
const backBtn = document.getElementById('ob-back');
const nextBtn = document.getElementById('ob-next');
const skipBtn = document.getElementById('ob-skip');
const closeBtn = document.getElementById('ob-close');
const globalError = document.getElementById('ob-global-error');

const languagesEl = document.getElementById('ob-languages');
const langError = document.getElementById('ob-lang-error');

const providerSelect = document.getElementById('ob-provider');
const customFields = document.getElementById('ob-custom');
const protocolSelect = document.getElementById('ob-protocol');
const baseUrlInput = document.getElementById('ob-base-url');
const keyLabel = document.getElementById('ob-key-label');
const keyInput = document.getElementById('ob-key');
const keyHint = document.getElementById('ob-key-hint');
const loadBtn = document.getElementById('ob-load');
const loadStatus = document.getElementById('ob-load-status');
const modelField = document.getElementById('ob-model-field');
const modelSelect = document.getElementById('ob-model');
const manualField = document.getElementById('ob-model-manual-field');
const manualInput = document.getElementById('ob-model-manual');
const modelToggle = document.getElementById('ob-model-toggle');
const modelOptions = document.getElementById('ob-model-options');
const reasoningField = document.getElementById('ob-reasoning-field');
const reasoningSelect = document.getElementById('ob-reasoning');
const webSearchToggle = document.getElementById('ob-web');
const webSearchLabel = document.getElementById('ob-web-label');
const webSearchHint = document.getElementById('ob-web-hint');
const testBtn = document.getElementById('ob-test');
const testStatus = document.getElementById('ob-test-status');
const providerError = document.getElementById('ob-error');

const screenRadios = [...document.querySelectorAll('input[name="ob-screen"]')];
const monitorField = document.getElementById('ob-monitor-field');
const monitorSelect = document.getElementById('ob-monitor-select');
const screenMap = document.getElementById('ob-screen-map');
const positionRadios = [...document.querySelectorAll('input[name="ob-position"]')];
const positionCurrent = document.getElementById('ob-position-current');
const cpRoot = document.getElementById('ob-cp');
const cpTrack = document.getElementById('ob-cp-track');
const cpFill = document.getElementById('ob-cp-fill');
const cpThumb = document.getElementById('ob-cp-thumb');
const cpLevel = document.getElementById('ob-cp-level');
const cpName = document.getElementById('ob-cp-name');
const cpDesc = document.getElementById('ob-cp-desc');
const cpDots = [...cpTrack.querySelectorAll('.level-dot')];
const cpLabels = [...document.querySelectorAll('#ob-cp-labels span')];
const windowError = document.getElementById('ob-window-error');

const ctxRoot = document.getElementById('ob-ctx');
const ctxTrack = document.getElementById('ob-ctx-track');
const ctxFill = document.getElementById('ob-ctx-fill');
const ctxThumb = document.getElementById('ob-ctx-thumb');
const ctxLevel = document.getElementById('ob-ctx-level');
const ctxName = document.getElementById('ob-ctx-name');
const ctxDesc = document.getElementById('ob-ctx-desc');
const ctxDots = [...ctxTrack.querySelectorAll('.level-dot')];
const ctxLabels = [...document.querySelectorAll('#ob-ctx-labels span')];
const ctxScreenshotToggle = document.getElementById('ob-ctx-screenshot');
const ctxSelectionToggle = document.getElementById('ob-ctx-selection');
const ctxWindowToggle = document.getElementById('ob-ctx-window');
const contextError = document.getElementById('ob-context-error');

const CONTEXT_LEVELS = {
  0: { nameKey: 'settings.auto_context.level_1.name', descKey: 'settings.auto_context.level_1.desc' },
  1: { nameKey: 'settings.auto_context.level_2.name', descKey: 'settings.auto_context.level_2.desc' },
  2: { nameKey: 'settings.auto_context.level_3.name', descKey: 'settings.auto_context.level_3.desc' },
};

const CLOSE_PROTECTION = {
  1: { nameKey: 'settings.close_protection.level_1.name', descKey: 'settings.close_protection.level_1.desc' },
  2: { nameKey: 'settings.close_protection.level_2.name', descKey: 'settings.close_protection.level_2.desc' },
  3: { nameKey: 'settings.close_protection.level_3.name', descKey: 'settings.close_protection.level_3.desc' },
  4: { nameKey: 'settings.close_protection.level_4.name', descKey: 'settings.close_protection.level_4.desc' },
};

const themesEl = document.getElementById('ob-themes');
const themeModeButtons = [...document.querySelectorAll('#ob-theme-modes [data-theme-mode]')];
const themeError = document.getElementById('ob-theme-error');
const hotkeyBtn = document.getElementById('ob-hotkey');
const hotkeyValue = document.getElementById('ob-hotkey-value');
const hotkeyError = document.getElementById('ob-hotkey-error');
const autostartToggle = document.getElementById('ob-autostart');
const autostartState = document.getElementById('ob-autostart-state');
const autostartError = document.getElementById('ob-autostart-error');

const doneHint = document.getElementById('ob-done-hint');
const sumProvider = document.getElementById('ob-sum-provider');
const sumModel = document.getElementById('ob-sum-model');
const sumHotkey = document.getElementById('ob-sum-hotkey');
const sumTheme = document.getElementById('ob-sum-theme');
const doneError = document.getElementById('ob-done-error');

const onboardingWindow = getCurrentWindow();

let step = 0;
let busy = false;
let settings = {};
let providersState = null;
let languages = [];
let themes = [];
let monitors = [];
let currentLangId = '';
let themeId = 'orange';
let themeMode = 'auto';
let recording = false;
let suspendReady = Promise.resolve();
let autostartSaving = false;
let keySavePromise = null;
let connectionSavePromise = null;
let manualActivation = null;
let cpDragging = false;
let cpPointerId = null;
let cpRaw = 2;
let ctxDragging = false;
let ctxPointerId = null;
let ctxRaw = 0;
const providerUi = {
  busy: false,
  loading: false,
  testing: false,
  manualModel: false,
  manualDraft: null,
  status: '',
  error: '',
  testMessage: '',
  testIsError: false,
};

function sameId(a, b) {
  return String(a || '').toLowerCase() === String(b || '').toLowerCase();
}

function formatHotkey(value) {
  return String(value || '')
    .split('+')
    .map((part) => (part === 'Super' ? 'Win' : part))
    .join(' + ');
}

function modelDisplayName(model) {
  return model.alias || model.catalog_name || model.id;
}

function modelOptionLabel(model) {
  const name = modelDisplayName(model);
  return name === model.id ? model.id : `${name} — ${model.id}`;
}

function reasoningLabel(level) {
  return t(`settings.providers.reasoning.${REASONING_LEVELS.includes(level) ? level : 'off'}`);
}

function reasoningLevelsFor(model) {
  const meta = Array.isArray(model?.capabilities?.reasoning_levels)
    ? model.capabilities.reasoning_levels
    : [];
  return meta.length
    ? REASONING_LEVELS.filter((level) => level === 'off' || meta.includes(level))
    : REASONING_LEVELS;
}

function themeDisplayName(entry) {
  const key = THEME_NAME_KEYS[String(entry?.id || '').toLowerCase()];
  return key ? t(key) : entry?.id || '';
}

function themeModeLabel(mode) {
  return t(`settings.theme.mode_${['auto', 'dark', 'light'].includes(mode) ? mode : 'auto'}`);
}

function providerById(id) {
  return providersState?.providers?.find((p) => p.id === id) || null;
}

function selectedProvider() {
  if (!providersState) return null;
  return providerById(providersState.active_provider) || providersState.providers?.[0] || null;
}

function enabledModels(provider) {
  return (provider?.models || []).filter((m) => m.enabled !== false);
}

function activeModel(provider) {
  if (!provider || !providersState) return null;
  return provider.models.find((m) => m.id === providersState.active_model) || null;
}

function providerErrorsVisible() {
  providerError.textContent = providerUi.error || '';
  providerError.hidden = !providerUi.error;
  loadStatus.textContent = providerUi.status || '';
  loadStatus.hidden = !providerUi.status || Boolean(providerUi.error);
}

function setProviderError(message) {
  providerUi.error = message || '';
  if (message) providerUi.status = '';
  providerErrorsVisible();
}

function setProviderStatus(message) {
  providerUi.status = message || '';
  if (message) providerUi.error = '';
  providerErrorsVisible();
}

function renderProviderTest() {
  if (!testBtn || !testStatus) return;
  testBtn.textContent = t(
    providerUi.testing ? 'onboarding.provider.testing' : 'onboarding.provider.test',
  );
  testBtn.disabled = providerUi.busy || providerUi.testing;
  testStatus.textContent = providerUi.testMessage || '';
  testStatus.hidden = !providerUi.testMessage;
  testStatus.className = `ob-status${
    providerUi.testMessage ? (providerUi.testIsError ? ' error' : ' ok') : ''
  }`;
}

function clearProviderMessages() {
  providerUi.error = '';
  providerUi.status = '';
  providerUi.testMessage = '';
  providerUi.testIsError = false;
  providerErrorsVisible();
  renderProviderTest();
}

function showGlobalError(message) {
  globalError.textContent = message || '';
  globalError.hidden = !message;
}

function renderFooter() {
  backBtn.disabled = busy || step === 0;
  nextBtn.textContent =
    step === STEPS.length - 1 ? t('onboarding.finish') : t('onboarding.next');
  nextBtn.disabled = busy || providerUi.busy;
  skipBtn.hidden = step === STEPS.length - 1;
}

function renderDots() {
  if (dots.children.length !== STEPS.length) {
    dots.replaceChildren();
    STEPS.forEach(() => {
      const dot = document.createElement('span');
      dot.className = 'ob-dot';
      dot.setAttribute('aria-hidden', 'true');
      dots.append(dot);
    });
  }
  [...dots.children].forEach((dot, index) => {
    dot.className = `ob-dot${index < step ? ' done' : ''}${index === step ? ' current' : ''}`;
  });
  dots.setAttribute('aria-valuemax', String(STEPS.length));
  dots.setAttribute('aria-valuenow', String(step + 1));
  dots.setAttribute('aria-valuetext', t('onboarding.step_of', {
    current: step + 1,
    total: STEPS.length,
  }));
}

function renderStep() {
  showGlobalError('');
  slides.forEach((slide, index) => {
    const active = index === step;
    slide.inert = !active;
    slide.setAttribute('aria-hidden', String(!active));
  });
  track.style.transform = `translateX(-${step * 100}%)`;
  renderDots();
  renderFooter();
  const current = STEPS[step];
  if (current === 'language') renderLanguages();
  if (current === 'provider') renderProviderStep();
  if (current === 'window') renderWindowStep();
  if (current === 'placement') renderPlacementStep();
  if (current === 'appearance') {
    renderThemes();
    renderThemeModes();
    renderHotkey();
    renderAutostart();
  }
  if (current === 'done') renderDone();
}

function renderLanguages() {
  langError.hidden = true;
  langError.textContent = '';
  languagesEl.replaceChildren();
  languages.forEach((lang) => {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = `ob-lang-choice${sameId(lang.id, currentLangId) ? ' selected' : ''}`;
    button.setAttribute('role', 'radio');
    button.setAttribute('aria-checked', String(sameId(lang.id, currentLangId)));
    const radio = document.createElement('span');
    radio.className = 'ob-radio';
    radio.setAttribute('aria-hidden', 'true');
    const name = document.createElement('span');
    name.className = 'ob-lang-name';
    name.textContent = lang.name;
    const code = document.createElement('span');
    code.className = 'ob-lang-code';
    code.textContent = lang.code;
    button.append(radio, name, code);
    if (lang.builtin) {
      const badge = document.createElement('span');
      badge.className = 'ob-badge';
      badge.textContent = t('settings.ui_language.builtin');
      button.append(badge);
    }
    button.addEventListener('click', () => selectLanguage(lang.id));
    languagesEl.append(button);
  });
}

async function selectLanguage(id) {
  if (sameId(id, currentLangId)) return;
  langError.hidden = true;
  try {
    await invoke('set_ui_language', { id });
    await I18n.load();
    I18n.apply();
    const ui = await invoke('get_ui_language');
    currentLangId = ui?.id || id;
    renderStep();
  } catch (err) {
    langError.textContent = String(err);
    langError.hidden = false;
    renderLanguages();
  }
}

function renderProviderKey() {
  const provider = selectedProvider();
  if (!provider) return;
  keyLabel.textContent = provider.requires_key
    ? t('settings.providers.api_key_label')
    : t('settings.providers.api_key_optional');
  keyInput.placeholder = provider.has_key
    ? t('settings.providers.api_key_saved_placeholder', { mask: provider.key_mask })
    : t('settings.providers.api_key_placeholder');
  keyHint.textContent = t('onboarding.provider.key_hint', { provider: provider.name });
}

function renderProviderStep() {
  if (!providersState) return;
  const provider = selectedProvider();
  if (!provider) return;

  providerSelect.replaceChildren();
  PROVIDER_CATEGORY_ORDER.forEach((cat) => {
    const items = providersState.providers.filter((p) => p.category === cat);
    if (!items.length) return;
    const group = document.createElement('optgroup');
    group.label = t(`settings.providers.category.${cat}`);
    items.forEach((p) => {
      const option = document.createElement('option');
      option.value = p.id;
      option.textContent = p.name;
      group.append(option);
    });
    providerSelect.append(group);
  });
  providerSelect.value = provider.id;
  providerSelect.disabled = providerUi.busy;

  customFields.hidden = provider.id !== 'custom';
  if (provider.id === 'custom') {
    protocolSelect.replaceChildren();
    PROVIDER_PROTOCOLS.forEach((proto) => {
      const option = document.createElement('option');
      option.value = proto;
      option.textContent = t(`settings.providers.protocol.${proto}`);
      protocolSelect.append(option);
    });
    protocolSelect.value = PROVIDER_PROTOCOLS.includes(provider.protocol)
      ? provider.protocol
      : 'openai_compat';
    protocolSelect.disabled = providerUi.busy;
    baseUrlInput.value = provider.base_url || '';
    baseUrlInput.placeholder = t('settings.providers.base_url_required');
    baseUrlInput.disabled = providerUi.busy;
  }

  renderProviderKey();
  keyInput.disabled = providerUi.busy;
  loadBtn.textContent = providerUi.loading
    ? t('settings.providers.loading')
    : t('onboarding.provider.load_models');
  loadBtn.disabled = providerUi.busy;
  providerErrorsVisible();

  const models = enabledModels(provider);
  const manual = providerUi.manualModel || models.length === 0;
  modelField.hidden = manual;
  manualField.hidden = !manual;
  modelSelect.replaceChildren();
  const placeholder = document.createElement('option');
  placeholder.value = '';
  placeholder.textContent = t('settings.providers.model_placeholder');
  modelSelect.append(placeholder);
  models.forEach((model) => {
    const option = document.createElement('option');
    option.value = model.id;
    option.textContent = modelOptionLabel(model);
    modelSelect.append(option);
  });
  const active = activeModel(provider);
  modelSelect.value = active ? active.id : '';
  modelSelect.disabled = providerUi.busy;

  manualInput.placeholder = t('onboarding.provider.manual_placeholder');
  manualInput.disabled = providerUi.busy;
  const draft = providerUi.manualDraft;
  manualInput.value = draft !== null ? draft : active ? active.id : '';

  modelToggle.hidden = models.length === 0;
  modelToggle.textContent = manual
    ? t('onboarding.provider.manual_toggle_back')
    : t('onboarding.provider.manual_toggle');
  modelToggle.disabled = providerUi.busy;

  const optionsVisible = Boolean(active);
  modelOptions.hidden = !optionsVisible;
  if (active) {
    const caps = active.capabilities || {};
    reasoningField.hidden = !caps.supports_reasoning;
    reasoningSelect.replaceChildren();
    const reasoningLevels = reasoningLevelsFor(active);
    reasoningLevels.forEach((level) => {
      const option = document.createElement('option');
      option.value = level;
      option.textContent = reasoningLabel(level);
      reasoningSelect.append(option);
    });
    reasoningSelect.value = reasoningLevels.includes(active.reasoning_level)
      ? active.reasoning_level
      : 'off';
    reasoningSelect.disabled = providerUi.busy;

    webSearchToggle.checked = providersState.global_web_search === true && Boolean(caps.supports_web_search);
    webSearchToggle.disabled = providerUi.busy || !caps.supports_web_search;
    webSearchLabel.textContent = t('settings.providers.web_search_toggle');
    webSearchHint.textContent = caps.supports_web_search
      ? t('settings.providers.web_search_cost_warning')
      : t('onboarding.provider.web_search_unsupported');
  }
  renderProviderTest();
}

async function saveKeyDraft() {
  if (keySavePromise) return keySavePromise;
  const provider = selectedProvider();
  if (!provider) return true;
  const value = keyInput.value.trim();
  if (!value) return true;
  keySavePromise = (async () => {
    try {
      const next = await invoke('set_secret', { key: `provider:${provider.id}`, value });
      providersState = next;
      keyInput.value = '';
      renderProviderKey();
      return true;
    } catch (err) {
      setProviderError(String(err));
      return false;
    } finally {
      keySavePromise = null;
    }
  })();
  return keySavePromise;
}

function saveCustomConnection() {
  const provider = selectedProvider();
  if (!provider || provider.id !== 'custom') return Promise.resolve(true);
  if (connectionSavePromise) return connectionSavePromise;
  const rawUrl = baseUrlInput.value.trim();
  if (!rawUrl) {
    setProviderError(t('error.provider_base_url', { provider: provider.name }));
    return Promise.resolve(false);
  }
  connectionSavePromise = (async () => {
    try {
      const next = await invoke('save_provider', {
        providerId: 'custom',
        apiKey: null,
        baseUrl: rawUrl,
        protocol: protocolSelect.value,
        auth: null,
        authHeader: null,
        headers: null,
      });
      providersState = next;
      return true;
    } catch (err) {
      setProviderError(String(err));
      return false;
    } finally {
      connectionSavePromise = null;
    }
  })();
  return connectionSavePromise;
}

async function activateModel(providerId, modelId) {
  const id = modelId.trim();
  let next = await invoke('add_custom_model', { providerId, modelId: id, alias: null });
  next = await invoke('set_active_model', { providerId, modelId: id });
  return next;
}

async function onProviderChange() {
  if (providerUi.busy) return;
  const nextProviderId = providerSelect.value;
  const previous = selectedProvider();
  if (previous && previous.id === nextProviderId) return;
  clearProviderMessages();
  providerUi.busy = true;
  renderProviderStep();
  renderFooter();
  try {
    if (previous && keyInput.value.trim()) {
      const saved = await saveKeyDraft();
      if (!saved) return;
    }
    const next = await invoke('set_active_model', {
      providerId: nextProviderId,
      modelId: '',
    });
    providersState = next;
    providerUi.manualModel = false;
    providerUi.manualDraft = null;
    keyInput.value = '';
  } catch (err) {
    setProviderError(String(err));
  } finally {
    providerUi.busy = false;
    renderProviderStep();
    renderFooter();
  }
}

async function onKeyCommit() {
  if (providerUi.busy) return;
  clearProviderMessages();
  const ok = await saveKeyDraft();
  if (ok) setProviderStatus(t('settings.providers.saved'));
}

async function onCustomChange() {
  if (providerUi.busy) return;
  clearProviderMessages();
  if (!baseUrlInput.value.trim()) {
    providerErrorsVisible();
    return;
  }
  const ok = await saveCustomConnection();
  if (ok) {
    providerUi.status = t('settings.providers.saved');
    renderProviderStep();
  } else {
    providerErrorsVisible();
  }
}

async function refreshModels() {
  if (providerUi.busy) return;
  const provider = selectedProvider();
  if (!provider) return;
  clearProviderMessages();
  providerUi.busy = true;
  providerUi.loading = true;
  renderProviderStep();
  renderFooter();
  let loaded = false;
  try {
    if (provider.id === 'custom') {
      if (!(await saveCustomConnection())) return;
    }
    if (!(await saveKeyDraft())) return;
    const next = await invoke('refresh_provider_models', { providerId: provider.id });
    providersState = next;
    const current = selectedProvider();
    const inCatalog = current ? current.models.filter((m) => m.in_catalog).length : 0;
    const count = inCatalog || (current ? current.models.length : 0);
    providerUi.status = t('onboarding.provider.loaded', { count });
    providerUi.manualModel = false;
    providerUi.manualDraft = null;
    loaded = true;
  } catch (err) {
    providerUi.error = String(err);
    providerUi.status = '';
    const current = selectedProvider();
    if (!current || enabledModels(current).length === 0) {
      providerUi.manualModel = true;
    }
  } finally {
    providerUi.busy = false;
    providerUi.loading = false;
    if (loaded) providerUi.error = '';
    renderProviderStep();
    renderFooter();
  }
}

async function onModelSelectChange() {
  if (providerUi.busy) return;
  const provider = selectedProvider();
  if (!provider) return;
  clearProviderMessages();
  const modelId = modelSelect.value.trim();
  if (!modelId) {
    providerUi.busy = true;
    try {
      providersState = await invoke('set_active_model', {
        providerId: provider.id,
        modelId: '',
      });
      providerUi.manualDraft = null;
    } catch (err) {
      providerUi.error = String(err);
    } finally {
      providerUi.busy = false;
      renderProviderStep();
      renderFooter();
    }
    return;
  }
  providerUi.busy = true;
  try {
    providersState = await activateModel(provider.id, modelId);
    providerUi.manualModel = false;
    providerUi.manualDraft = null;
  } catch (err) {
    providerUi.error = String(err);
  } finally {
    providerUi.busy = false;
    renderProviderStep();
    renderFooter();
  }
}

function onManualModelCommit() {
  if (manualActivation) return manualActivation;
  const provider = selectedProvider();
  if (!provider) return Promise.resolve();
  const modelId = manualInput.value.trim();
  if (!modelId) {
    manualInput.focus();
    return Promise.resolve();
  }
  const active = activeModel(provider);
  if (active && active.id === modelId) {
    providerUi.error = '';
    providerErrorsVisible();
    return Promise.resolve();
  }
  clearProviderMessages();
  manualActivation = (async () => {
    try {
      providersState = await activateModel(provider.id, modelId);
      providerUi.manualDraft = null;
    } catch (err) {
      providerUi.error = String(err);
    } finally {
      manualActivation = null;
      renderProviderStep();
      renderFooter();
    }
  })();
  return manualActivation;
}

function onModelToggle() {
  if (providerUi.busy) return;
  const provider = selectedProvider();
  if (!provider) return;
  const models = enabledModels(provider);
  if (!models.length) return;
  providerUi.manualModel = !providerUi.manualModel;
  if (!providerUi.manualModel) providerUi.manualDraft = null;
  renderProviderStep();
}

async function onReasoningChange() {
  if (providerUi.busy) return;
  const provider = selectedProvider();
  const active = activeModel(provider);
  if (!provider || !active) return;
  clearProviderMessages();
  try {
    providersState = await invoke('update_model', {
      providerId: provider.id,
      modelId: active.id,
      update: { reasoning_level: reasoningSelect.value },
    });
  } catch (err) {
    providerUi.error = String(err);
  }
  renderProviderStep();
}

async function onWebSearchChange() {
  if (providerUi.busy || !providersState) return;
  clearProviderMessages();
  try {
    providersState = await invoke('set_provider_options', {
      autoDetect: providersState.auto_detect !== false,
      globalWebSearch: webSearchToggle.checked,
    });
  } catch (err) {
    providerUi.error = String(err);
  }
  renderProviderStep();
}

async function commitProviderStep() {
  if (providerUi.busy) return false;
  if (manualActivation) await manualActivation;
  clearProviderMessages();
  const provider = selectedProvider();
  if (!provider) return false;
  if (provider.id === 'custom') {
    if (!(await saveCustomConnection())) {
      providerErrorsVisible();
      return false;
    }
  }
  if (!(await saveKeyDraft())) return false;
  const current = selectedProvider();
  if (!current) return false;
  if (current.requires_key && !current.has_key) {
    providerUi.error = t('onboarding.provider.key_required', { provider: current.name });
    providerErrorsVisible();
    keyInput.focus();
    return false;
  }
  const models = enabledModels(current);
  const manual = providerUi.manualModel || models.length === 0;
  const modelId = (manual ? manualInput.value : modelSelect.value).trim();
  if (!modelId) {
    providerUi.error = t('onboarding.provider.model_required');
    providerErrorsVisible();
    (manual ? manualInput : modelSelect).focus();
    return false;
  }
  const active = activeModel(current);
  if (!active || active.id !== modelId) {
    try {
      providersState = await activateModel(current.id, modelId);
      providerUi.manualDraft = null;
    } catch (err) {
      providerUi.error = String(err);
      providerErrorsVisible();
      return false;
    }
  }
  return true;
}

async function testConnection() {
  if (providerUi.busy || busy) return;
  clearProviderMessages();
  const saved = await commitProviderStep();
  if (!saved) return;
  providerUi.busy = true;
  providerUi.testing = true;
  renderProviderStep();
  renderFooter();
  try {
    const result = await invoke('test_provider_connection');
    providerUi.testMessage = t('onboarding.provider.test_ok', {
      model: result.model,
      ms: result.latency_ms,
    });
    providerUi.testIsError = false;
  } catch (err) {
    providerUi.testMessage = t('onboarding.provider.test_failed', { err: String(err) });
    providerUi.testIsError = true;
  } finally {
    providerUi.testing = false;
    providerUi.busy = false;
    renderProviderStep();
    renderFooter();
  }
}

function positionLabel(position) {
  const value = POSITION_VALUES.includes(position) ? position : 'center-below';
  return t(`position.${value.replace('-', '_')}`);
}

function showWindowError(message) {
  windowError.textContent = message || '';
  windowError.hidden = !message;
}

function setCloseSliderPos(pos) {
  const pct = (Math.min(3, Math.max(0, pos)) / 3) * 100;
  cpThumb.style.left = `${pct}%`;
  cpFill.style.width = `${pct}%`;
}

function setCloseSliderMarks(level) {
  cpDots.forEach((dot) => {
    const l = Number(dot.dataset.level);
    dot.classList.toggle('on', l <= level);
    dot.classList.toggle('current', l === level);
  });
  cpLabels.forEach((label) => {
    const l = Number(label.dataset.level);
    label.classList.toggle('on', l <= level);
    label.classList.toggle('current', l === level);
  });
}

function renderProtection() {
  const level = Math.min(4, Math.max(1, Math.round(Number(settings.close_protection) || 3)));
  settings.close_protection = level;
  const info = CLOSE_PROTECTION[level];
  const name = t(info.nameKey);
  cpLevel.textContent = t('settings.close_protection.level', { level });
  cpName.textContent = name;
  cpDesc.textContent = t(info.descKey);
  cpTrack.setAttribute('aria-valuenow', String(level));
  cpTrack.setAttribute('aria-valuetext', t('settings.close_protection.valuetext', { level, name }));
  setCloseSliderMarks(level);
  if (!cpDragging) setCloseSliderPos(level - 1);
}

async function commitProtection(level) {
  const next = Math.min(4, Math.max(1, Math.round(level)));
  const changed = next !== settings.close_protection;
  settings.close_protection = next;
  renderProtection();
  if (changed) {
    showWindowError('');
    try {
      await invoke('set_close_protection', { level: next });
    } catch (err) {
      showWindowError(String(err));
    }
  }
}

function closeRawFromX(clientX) {
  const rect = cpTrack.getBoundingClientRect();
  const tRaw = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
  return tRaw * 3;
}

// Pulls the thumb toward the nearest point as the pointer approaches it.
function closeMagneticPos(raw) {
  const nearest = Math.round(raw);
  const dist = Math.abs(raw - nearest);
  if (dist >= 0.5) return raw;
  const pull = (1 - dist / 0.5) ** 1.6;
  return raw + (nearest - raw) * pull;
}

function dragCloseSlider(clientX) {
  cpRaw = closeRawFromX(clientX);
  setCloseSliderPos(closeMagneticPos(cpRaw));
  setCloseSliderMarks(Math.round(cpRaw) + 1);
}

function endCloseDrag(cancelled) {
  if (!cpDragging) return;
  cpDragging = false;
  cpRoot.classList.remove('dragging');
  try {
    cpTrack.releasePointerCapture(cpPointerId);
  } catch {}
  cpPointerId = null;
  if (cancelled) renderProtection();
  else commitProtection(Math.round(cpRaw) + 1);
}

function setContextSliderPos(pos) {
  const pct = (Math.min(2, Math.max(0, pos)) / 2) * 100;
  ctxThumb.style.left = `${pct}%`;
  ctxFill.style.width = `${pct}%`;
}

function setContextSliderMarks(level) {
  const shown = level + 1;
  ctxDots.forEach((dot) => {
    const l = Number(dot.dataset.level);
    dot.classList.toggle('on', l <= shown);
    dot.classList.toggle('current', l === shown);
  });
  ctxLabels.forEach((label) => {
    const l = Number(label.dataset.level);
    label.classList.toggle('on', l <= shown);
    label.classList.toggle('current', l === shown);
  });
}

function showContextError(message) {
  contextError.textContent = message || '';
  contextError.hidden = !message;
}

function renderContext() {
  const level = Math.min(2, Math.max(0, Math.round(Number(settings.auto_context_level) || 0)));
  settings.auto_context_level = level;
  const info = CONTEXT_LEVELS[level];
  const name = t(info.nameKey);
  const shown = level + 1;
  ctxLevel.textContent = t('settings.auto_context.level', { level: shown });
  ctxName.textContent = name;
  ctxDesc.textContent = t(info.descKey);
  ctxTrack.setAttribute('aria-valuenow', String(shown));
  ctxTrack.setAttribute('aria-valuetext', t('settings.auto_context.valuetext', { level: shown, name }));
  setContextSliderMarks(level);
  if (!ctxDragging) setContextSliderPos(level);
}

async function commitContextLevel(level) {
  const next = Math.min(2, Math.max(0, Math.round(level)));
  const changed = next !== settings.auto_context_level;
  settings.auto_context_level = next;
  renderContext();
  if (changed) {
    showContextError('');
    try {
      await invoke('set_auto_context_level', { level: next });
    } catch (err) {
      showContextError(String(err));
    }
  }
}

function contextRawFromX(clientX) {
  const rect = ctxTrack.getBoundingClientRect();
  const tRaw = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
  return tRaw * 2;
}

function dragContextSlider(clientX) {
  ctxRaw = contextRawFromX(clientX);
  setContextSliderPos(ctxRaw);
  setContextSliderMarks(Math.round(ctxRaw));
}

function endContextDrag(cancelled) {
  if (!ctxDragging) return;
  ctxDragging = false;
  ctxRoot.classList.remove('dragging');
  try {
    ctxTrack.releasePointerCapture(ctxPointerId);
  } catch {}
  ctxPointerId = null;
  if (cancelled) renderContext();
  else commitContextLevel(Math.round(ctxRaw));
}

function renderContextTypes() {
  ctxScreenshotToggle.checked = settings.auto_context_screenshot_enabled !== false;
  ctxSelectionToggle.checked = settings.auto_context_selection_enabled !== false;
  ctxWindowToggle.checked = settings.auto_context_window_enabled !== false;
}

async function saveContextTypes() {
  settings.auto_context_screenshot_enabled = ctxScreenshotToggle.checked;
  settings.auto_context_selection_enabled = ctxSelectionToggle.checked;
  settings.auto_context_window_enabled = ctxWindowToggle.checked;
  showContextError('');
  try {
    await invoke('set_auto_context_types', {
      screenshotEnabled: ctxScreenshotToggle.checked,
      selectionEnabled: ctxSelectionToggle.checked,
      windowEnabled: ctxWindowToggle.checked,
    });
  } catch (err) {
    showContextError(String(err));
  }
}

function renderWindowStep() {
  const screenValue = ['primary', 'active', 'cursor', 'custom'].includes(settings.screen)
    ? settings.screen
    : 'primary';
  screenRadios.forEach((radio) => {
    radio.checked = radio.value === screenValue;
  });
  monitorField.hidden = screenValue !== 'custom';
  monitorSelect.replaceChildren();
  monitors.forEach((monitor, index) => {
    const option = document.createElement('option');
    option.value = monitor.id;
    option.textContent =
      t('settings.monitor.option', {
        n: index + 1,
        w: monitor.width,
        h: monitor.height,
      }) + (monitor.primary ? t('settings.monitor.primary') : '');
    monitorSelect.append(option);
  });
  if (!monitors.some((monitor) => monitor.id === settings.monitor) && monitors.length) {
    settings.monitor = monitors[0].id;
  }
  monitorSelect.value = settings.monitor || '';
  showContextError('');
  renderContext();
  renderContextTypes();
}

function renderPlacementStep() {
  showWindowError('');
  const position = POSITION_VALUES.includes(settings.position) ? settings.position : 'center-below';
  positionRadios.forEach((radio) => {
    radio.checked = radio.value === position;
  });
  screenMap.dataset.position = position;
  positionCurrent.textContent = positionLabel(position);
  renderProtection();
}

async function savePlacement() {
  showWindowError('');
  try {
    await invoke('set_placement', {
      screen: settings.screen || 'primary',
      monitor: settings.monitor || '',
      position: settings.position || 'center-below',
    });
  } catch (err) {
    showWindowError(String(err));
  }
}

function onScreenChange(radio) {
  if (!radio.checked) return;
  settings.screen = radio.value;
  if (settings.screen === 'custom' && !settings.monitor && monitors.length) {
    settings.monitor = monitors[0].id;
  }
  monitorField.hidden = settings.screen !== 'custom';
  monitorSelect.value = settings.monitor || '';
  if (settings.screen === 'custom') {
    requestAnimationFrame(() => monitorField.scrollIntoView({ block: 'nearest' }));
  }
  savePlacement();
}

function renderThemes() {
  themeError.hidden = true;
  themeError.textContent = '';
  themesEl.replaceChildren();
  themes.forEach((entry) => {
    const selected = sameId(themeId, entry.id);
    const button = document.createElement('button');
    button.type = 'button';
    button.className = `ob-theme-circle${selected ? ' selected' : ''}`;
    button.setAttribute('role', 'radio');
    button.setAttribute('aria-checked', String(selected));
    const label = themeDisplayName(entry);
    button.title = label;
    button.setAttribute('aria-label', label);
    const dot = document.createElement('span');
    dot.className = 'ob-theme-circle-dot';
    dot.setAttribute('aria-hidden', 'true');
    dot.style.setProperty('--sw-accent', entry.accent_solid || 'var(--accent-solid)');
    button.append(dot);
    button.addEventListener('click', () => selectTheme(entry.id));
    themesEl.append(button);
  });
}

function renderThemeModes() {
  themeModeButtons.forEach((btn) => {
    const active = sameId(btn.dataset.themeMode, themeMode);
    btn.classList.toggle('active', active);
    btn.setAttribute('aria-pressed', String(active));
  });
}

async function loadThemeChoices() {
  const list = await invoke('list_themes', { scheme: Theme.systemScheme() });
  themes = Array.isArray(list) ? list : [];
}

async function syncThemeAfterChange() {
  await Theme.load();
  await loadThemeChoices();
  renderThemes();
  renderThemeModes();
}

async function selectTheme(id) {
  if (sameId(id, themeId)) return;
  themeError.hidden = true;
  themeError.textContent = '';
  try {
    await invoke('set_theme', { id });
    const entry = themes.find((item) => sameId(item.id, id));
    themeId = entry ? entry.id : id;
    await syncThemeAfterChange();
  } catch (err) {
    themeError.textContent = String(err);
    themeError.hidden = false;
  }
}

async function selectThemeMode(mode) {
  const target = sameId(mode, 'light') ? 'light' : sameId(mode, 'dark') ? 'dark' : 'auto';
  if (sameId(target, themeMode)) return;
  themeError.hidden = true;
  themeError.textContent = '';
  try {
    await invoke('set_theme_mode', { mode: target });
    themeMode = target;
    await syncThemeAfterChange();
  } catch (err) {
    themeError.textContent = String(err);
    themeError.hidden = false;
  }
}

function renderHotkey() {
  if (recording) return;
  hotkeyBtn.classList.remove('recording');
  hotkeyBtn.setAttribute('aria-pressed', 'false');
  hotkeyValue.textContent = formatHotkey(settings.hotkey || 'Ctrl+Space');
}

function showHotkeyError(message) {
  hotkeyError.textContent = message || '';
  hotkeyError.hidden = !message;
}

async function startRecording() {
  if (recording) return;
  recording = true;
  showHotkeyError('');
  hotkeyBtn.classList.add('recording');
  hotkeyBtn.setAttribute('aria-pressed', 'true');
  hotkeyValue.textContent = t('settings.hotkey.recording');
  suspendReady = invoke('suspend_hotkey').catch(() => {});
}

function cancelRecording() {
  if (!recording) return;
  recording = false;
  renderHotkey();
  invoke('restore_hotkey').catch(() => {});
}

function codeToKey(code) {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  return code;
}

async function recordKey(e) {
  if (!recording) return;
  if (e.key === 'Control' || e.key === 'Shift' || e.key === 'Alt' || e.key === 'Meta') return;
  if (e.key === 'Escape' || e.code === 'Escape') {
    cancelRecording();
    return;
  }
  const mods = [];
  if (e.ctrlKey) mods.push('Ctrl');
  if (e.altKey) mods.push('Alt');
  if (e.shiftKey) mods.push('Shift');
  if (e.metaKey) mods.push('Super');
  const key = codeToKey(e.code);
  if (!key) return;
  if (!mods.length && !/^F(?:[1-9]|1[0-9]|2[0-4])$/.test(key)) {
    showHotkeyError(t('settings.hotkey.error'));
    return;
  }
  const combo = [...mods, key].join('+');
  recording = false;
  hotkeyValue.textContent = t('settings.hotkey.saving');
  await suspendReady;
  try {
    settings.hotkey = await invoke('set_hotkey', { hotkey: combo });
  } catch (err) {
    showHotkeyError(String(err));
  }
  renderHotkey();
}

function renderAutostart() {
  const on = settings.autostart === true;
  autostartToggle.checked = on;
  autostartToggle.disabled = autostartSaving;
  autostartState.textContent = on ? t('settings.on') : t('settings.off');
  if (!autostartSaving) {
    autostartError.hidden = true;
    autostartError.textContent = '';
  }
}

async function onAutostartChange() {
  if (autostartSaving) return;
  autostartSaving = true;
  autostartError.hidden = true;
  autostartError.textContent = '';
  const wanted = autostartToggle.checked;
  renderAutostart();
  let message = '';
  try {
    settings.autostart = (await invoke('set_autostart', { enabled: wanted })) === true;
  } catch (err) {
    message = String(err);
  }
  autostartSaving = false;
  renderAutostart();
  if (message) {
    autostartError.textContent = message;
    autostartError.hidden = false;
  }
}

function renderDone() {
  doneError.hidden = true;
  doneError.textContent = '';
  const provider = selectedProvider();
  const model = activeModel(provider);
  sumProvider.textContent = provider ? provider.name : t('onboarding.done.not_configured');
  sumModel.textContent = model
    ? modelOptionLabel(model)
    : t('onboarding.done.not_configured');
  const hotkey = formatHotkey(settings.hotkey || 'Ctrl+Space');
  sumHotkey.textContent = hotkey;
  const themeEntry = themes.find((entry) => sameId(entry.id, themeId)) || themes[0];
  sumTheme.textContent = themeEntry
    ? `${themeDisplayName(themeEntry)} · ${themeModeLabel(themeMode)}`
    : t('onboarding.done.not_configured');
  doneHint.textContent = t('onboarding.done.hint', { hotkey });
}

async function goNext() {
  showGlobalError('');
  if (busy || providerUi.busy) return;
  if (STEPS[step] === 'done') {
    await completeOnboarding();
    return;
  }
  if (STEPS[step] === 'provider') {
    busy = true;
    renderFooter();
    let ok = false;
    try {
      ok = await commitProviderStep();
    } catch (err) {
      providerUi.error = String(err);
      providerErrorsVisible();
    }
    busy = false;
    renderFooter();
    if (!ok) return;
  }
  if (recording) cancelRecording();
  step += 1;
  renderStep();
}

function goBack() {
  if (busy || providerUi.busy) return;
  showGlobalError('');
  if (recording) cancelRecording();
  if (step === 0) return;
  step -= 1;
  renderStep();
}

async function completeOnboarding() {
  if (busy) return;
  busy = true;
  renderFooter();
  showGlobalError('');
  try {
    await invoke('complete_onboarding');
  } catch (err) {
    busy = false;
    renderFooter();
    const message = String(err);
    if (STEPS[step] === 'done') {
      doneError.textContent = message;
      doneError.hidden = false;
    } else {
      showGlobalError(message);
    }
  }
}

async function skipOnboarding() {
  if (busy) return;
  busy = true;
  skipBtn.disabled = true;
  showGlobalError('');
  try {
    await invoke('complete_onboarding');
  } catch (err) {
    busy = false;
    skipBtn.disabled = false;
    showGlobalError(String(err));
  }
}

async function loadData() {
  try {
    const [settingsData, languageList, themeList, providerData, monitorList] = await Promise.all([
      invoke('get_settings'),
      invoke('list_languages'),
      invoke('list_themes', { scheme: Theme.systemScheme() }),
      invoke('get_providers'),
      invoke('list_monitors').catch(() => []),
    ]);
    settings = settingsData || {};
    languages = Array.isArray(languageList) ? languageList : [];
    themes = Array.isArray(themeList) ? themeList : [];
    monitors = Array.isArray(monitorList) ? monitorList : [];
    if (providerData && Array.isArray(providerData.providers)) {
      providersState = providerData;
    }
    themeId = settings.theme || 'orange';
    themeMode = settings.theme_mode || 'auto';
  } catch (err) {
    console.error('Failed to load onboarding data:', err);
    showGlobalError(String(err));
  }
}

async function loadLanguage() {
  try {
    await I18n.load();
    I18n.apply();
    const ui = await invoke('get_ui_language');
    currentLangId = ui?.id || '';
  } catch (err) {
    console.error('Failed to load interface language:', err);
  }
}

async function loadTheme() {
  try {
    await Theme.load();
  } catch (err) {
    console.error('Failed to load interface theme:', err);
  }
  try {
    await Motion.load();
  } catch (err) {
    console.error('Failed to load animation settings:', err);
  }
}

function bindEvents() {
  backBtn.addEventListener('click', goBack);
  nextBtn.addEventListener('click', goNext);
  skipBtn.addEventListener('click', skipOnboarding);
  closeBtn.addEventListener('click', () => onboardingWindow.close());

  providerSelect.addEventListener('change', onProviderChange);
  keyInput.addEventListener('change', onKeyCommit);
  keyInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      keyInput.blur();
    }
  });
  protocolSelect.addEventListener('change', onCustomChange);
  baseUrlInput.addEventListener('change', onCustomChange);
  loadBtn.addEventListener('click', refreshModels);
  modelSelect.addEventListener('change', onModelSelectChange);
  manualInput.addEventListener('input', () => {
    providerUi.manualDraft = manualInput.value;
  });
  manualInput.addEventListener('change', onManualModelCommit);
  manualInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      manualInput.blur();
    }
  });
  modelToggle.addEventListener('click', onModelToggle);
  reasoningSelect.addEventListener('change', onReasoningChange);
  webSearchToggle.addEventListener('change', onWebSearchChange);
  testBtn.addEventListener('click', testConnection);

  screenRadios.forEach((radio) => {
    radio.addEventListener('change', () => onScreenChange(radio));
  });
  ctxTrack.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    ctxTrack.focus({ preventScroll: true });
    try {
      ctxTrack.setPointerCapture(e.pointerId);
    } catch {}
    ctxDragging = true;
    ctxPointerId = e.pointerId;
    ctxRoot.classList.add('dragging');
    dragContextSlider(e.clientX);
  });
  window.addEventListener('pointermove', (e) => {
    if (ctxDragging && e.pointerId === ctxPointerId) dragContextSlider(e.clientX);
  });
  window.addEventListener('pointerup', (e) => {
    if (!ctxDragging || e.pointerId !== ctxPointerId) return;
    dragContextSlider(e.clientX);
    endContextDrag(false);
  });
  window.addEventListener('pointercancel', (e) => {
    if (!ctxDragging || e.pointerId !== ctxPointerId) return;
    endContextDrag(true);
  });
  ctxTrack.addEventListener('keydown', (e) => {
    let next = Math.min(2, Math.max(0, Math.round(Number(settings.auto_context_level) || 0)));
    if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next += 1;
    else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next -= 1;
    else if (e.key === 'Home') next = 0;
    else if (e.key === 'End') next = 2;
    else return;
    e.preventDefault();
    e.stopPropagation();
    commitContextLevel(next);
  });
  [ctxScreenshotToggle, ctxSelectionToggle, ctxWindowToggle].forEach((toggle) => {
    toggle.addEventListener('change', saveContextTypes);
  });
  monitorSelect.addEventListener('change', () => {
    settings.monitor = monitorSelect.value;
    savePlacement();
  });
  positionRadios.forEach((radio) => {
    radio.addEventListener('change', () => {
      if (!radio.checked) return;
      settings.position = radio.value;
      screenMap.dataset.position = settings.position;
      positionCurrent.textContent = positionLabel(settings.position);
      savePlacement();
    });
  });
  cpTrack.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    cpTrack.focus({ preventScroll: true });
    try {
      cpTrack.setPointerCapture(e.pointerId);
    } catch {}
    cpDragging = true;
    cpPointerId = e.pointerId;
    cpRoot.classList.add('dragging');
    dragCloseSlider(e.clientX);
  });
  window.addEventListener('pointermove', (e) => {
    if (cpDragging && e.pointerId === cpPointerId) dragCloseSlider(e.clientX);
  });
  window.addEventListener('pointerup', (e) => {
    if (!cpDragging || e.pointerId !== cpPointerId) return;
    dragCloseSlider(e.clientX);
    endCloseDrag(false);
  });
  window.addEventListener('pointercancel', (e) => {
    if (!cpDragging || e.pointerId !== cpPointerId) return;
    endCloseDrag(true);
  });
  cpTrack.addEventListener('keydown', (e) => {
    let next = Math.min(4, Math.max(1, Math.round(Number(settings.close_protection) || 3)));
    if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next += 1;
    else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next -= 1;
    else if (e.key === 'Home') next = 1;
    else if (e.key === 'End') next = 4;
    else return;
    e.preventDefault();
    e.stopPropagation();
    commitProtection(next);
  });

  hotkeyBtn.addEventListener('click', () => {
    if (recording) cancelRecording();
    else startRecording();
  });
  themeModeButtons.forEach((btn) => {
    btn.addEventListener('click', () => selectThemeMode(btn.dataset.themeMode));
  });
  autostartToggle.addEventListener('change', onAutostartChange);

  window.addEventListener(
    'keydown',
    (e) => {
      if (!recording) return;
      e.preventDefault();
      e.stopPropagation();
      recordKey(e);
    },
    true,
  );
  window.addEventListener(
    'keyup',
    (e) => {
      if (!recording) return;
      e.preventDefault();
      e.stopPropagation();
    },
    true,
  );
  window.addEventListener('blur', () => {
    if (recording) cancelRecording();
  });
  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      onboardingWindow.close();
    }
  });
  listen('ping:autostart', (event) => {
    settings.autostart = event.payload === true;
    renderAutostart();
  }).catch(() => {});
}

bindEvents();

(async () => {
  await Promise.all([loadData(), loadLanguage(), loadTheme()]);
  if (document.activeElement && document.activeElement.blur) document.activeElement.blur();
  renderStep();
})();
