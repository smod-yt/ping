const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;

const CATEGORIES = {
  window: {
    title: 'Окно и экран',
    description: 'Экран вызова, положение окна на экране и горячая клавиша.',
    keywords: [
      'экран', 'монитор', 'дисплей', 'основной', 'активный', 'курсор', 'вручную', 'вызов',
      'положение', 'позиция', 'центр', 'выше', 'ниже', 'верхний', 'нижний', 'левый', 'правый', 'угол',
      'горячая', 'клавиша', 'клавиши', 'сочетание', 'hotkey', 'ctrl', 'space',
    ],
  },
  appearance: {
    title: 'Внешний вид',
    description: 'Кастомизация: цвета, размеры и шрифты интерфейса.',
    keywords: ['кастомизация', 'цвет', 'цвета', 'размер', 'размеры', 'шрифт', 'шрифты', 'тема', 'оформление'],
  },
  language: {
    title: 'Локализация',
    description: 'Язык интерфейса приложения.',
    keywords: ['локализация', 'язык', 'язык интерфейса', 'перевод', 'русский', 'английский', 'english'],
  },
  providers: {
    title: 'Провайдеры и модели',
    description: 'Провайдеры, API-ключи и модели для ответов.',
    keywords: ['провайдер', 'провайдеры', 'модель', 'модели', 'api', 'ключ', 'openrouter', 'openai', 'anthropic'],
  },
};

const EMPTY_TEXT = 'Настройки этого раздела пока не добавлены.';
const NOT_FOUND_TITLE = 'Ничего не найдено';
const NOT_FOUND_DESC = 'Попробуйте изменить поисковый запрос.';

const POSITIONS = {
  'center-below': 'Чуть ниже центра',
  'center-above': 'Чуть выше центра',
  'top-center': 'По центру вверху',
  'bottom-center': 'По центру внизу',
  'top-left': 'Левый верхний угол',
  'top-right': 'Правый верхний угол',
  'bottom-left': 'Левый нижний угол',
  'bottom-right': 'Правый нижний угол',
};

const buttons = [...document.querySelectorAll('.cat')];
const search = document.getElementById('search');
const catTitle = document.getElementById('cat-title');
const catDesc = document.getElementById('cat-desc');
const catEmpty = document.getElementById('cat-empty');
const windowSettings = document.getElementById('window-settings');
const screenMap = document.getElementById('screen-map');
const positionCurrent = document.getElementById('position-current');
const monitorField = document.getElementById('monitor-field');
const monitorSelect = document.getElementById('monitor-select');
const hotkeyBtn = document.getElementById('hotkey-btn');
const hotkeyValue = document.getElementById('hotkey-value');
const hotkeyError = document.getElementById('hotkey-error');
const versionEl = document.getElementById('version');
const screenRadios = [...document.querySelectorAll('input[name="screen"]')];
const positionRadios = [...document.querySelectorAll('input[name="position"]')];

let activeId = 'window';
let state = { hotkey: 'Ctrl+Space', screen: 'primary', monitor: '', position: 'center-below' };
let monitors = [];
let recording = false;
let suspendReady = Promise.resolve();

function matches(id, query) {
  const cat = CATEGORIES[id];
  const haystack = [cat.title, cat.description, ...cat.keywords].join(' ').toLowerCase();
  return query
    .toLowerCase()
    .split(/\s+/)
    .filter(Boolean)
    .every((token) => haystack.includes(token));
}

function render() {
  const query = search.value.trim();
  const visible = buttons.filter((btn) => matches(btn.dataset.cat, query));
  if (visible.length && !visible.some((btn) => btn.dataset.cat === activeId)) {
    activeId = visible[0].dataset.cat;
  }

  buttons.forEach((btn) => {
    const on = btn.dataset.cat === activeId && visible.includes(btn);
    btn.hidden = !visible.includes(btn);
    btn.classList.toggle('active', on);
    if (on) btn.setAttribute('aria-current', 'page');
    else btn.removeAttribute('aria-current');
  });

  const cat = CATEGORIES[activeId];
  if (cat && visible.length) {
    catTitle.textContent = cat.title;
    catDesc.textContent = cat.description;
    const hasControls = activeId === 'window';
    windowSettings.hidden = !hasControls;
    catEmpty.hidden = hasControls;
    catEmpty.textContent = EMPTY_TEXT;
  } else {
    catTitle.textContent = NOT_FOUND_TITLE;
    catDesc.textContent = NOT_FOUND_DESC;
    windowSettings.hidden = true;
    catEmpty.hidden = true;
  }
}

function formatHotkey(value) {
  return value
    .split('+')
    .map((part) => (part === 'Super' ? 'Win' : part))
    .join(' + ');
}

function renderHotkey() {
  if (recording) return;
  hotkeyBtn.classList.remove('recording');
  hotkeyBtn.setAttribute('aria-pressed', 'false');
  hotkeyValue.textContent = formatHotkey(state.hotkey);
}

function showHotkeyError(message) {
  hotkeyError.hidden = !message;
  hotkeyError.textContent = message || '';
}

function renderControls() {
  screenRadios.forEach((radio) => {
    radio.checked = radio.value === state.screen;
  });
  positionRadios.forEach((radio) => {
    radio.checked = radio.value === state.position;
  });
  const position = POSITIONS[state.position] ? state.position : 'center-below';
  screenMap.dataset.position = position;
  positionCurrent.textContent = POSITIONS[position];
  monitorField.hidden = state.screen !== 'custom';
  monitorSelect.innerHTML = '';
  monitors.forEach((monitor, index) => {
    const option = document.createElement('option');
    option.value = monitor.id;
    option.textContent = `Экран ${index + 1} — ${monitor.width}×${monitor.height}${monitor.primary ? ' (основной)' : ''}`;
    monitorSelect.append(option);
  });
  if (!monitors.some((monitor) => monitor.id === state.monitor) && monitors.length) {
    state.monitor = monitors[0].id;
  }
  monitorSelect.value = state.monitor;
  renderHotkey();
}

function savePlacement() {
  invoke('set_placement', {
    screen: state.screen,
    monitor: state.monitor,
    position: state.position,
  }).catch((err) => console.error('Не удалось сохранить положение окна:', err));
}

function codeToKey(code) {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  return code;
}

async function startRecording() {
  if (recording) return;
  recording = true;
  showHotkeyError('');
  hotkeyBtn.classList.add('recording');
  hotkeyBtn.setAttribute('aria-pressed', 'true');
  hotkeyValue.textContent = 'Нажмите комбинацию клавиш…';
  suspendReady = invoke('suspend_hotkey').catch(() => {});
}

function cancelRecording() {
  if (!recording) return;
  recording = false;
  renderHotkey();
  invoke('restore_hotkey').catch(() => {});
}

async function recordKey(e) {
  if (!recording) return;
  e.preventDefault();
  e.stopPropagation();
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
    showHotkeyError('Добавьте Ctrl, Alt, Shift или Win');
    return;
  }
  const combo = [...mods, key].join('+');
  recording = false;
  hotkeyValue.textContent = 'Сохранение…';
  await suspendReady;
  try {
    state.hotkey = await invoke('set_hotkey', { hotkey: combo });
    hotkeyBtn.classList.remove('recording');
    hotkeyBtn.setAttribute('aria-pressed', 'false');
    renderHotkey();
  } catch (err) {
    hotkeyBtn.classList.remove('recording');
    hotkeyBtn.setAttribute('aria-pressed', 'false');
    renderHotkey();
    showHotkeyError(String(err));
  }
}

window.addEventListener(
  'keydown',
  (e) => {
    if (recording) recordKey(e);
  },
  true,
);
window.addEventListener(
  'keyup',
  (e) => {
    if (recording) e.preventDefault();
  },
  true,
);

buttons.forEach((btn) => {
  btn.addEventListener('click', () => {
    activeId = btn.dataset.cat;
    render();
  });
});

search.addEventListener('input', render);

screenRadios.forEach((radio) => {
  radio.addEventListener('change', () => {
    state.screen = radio.value;
    if (state.screen === 'custom' && !state.monitor && monitors.length) {
      state.monitor = monitors[0].id;
    }
    renderControls();
    savePlacement();
  });
});

positionRadios.forEach((radio) => {
  radio.addEventListener('change', () => {
    state.position = radio.value;
    renderControls();
    savePlacement();
  });
});

monitorSelect.addEventListener('change', () => {
  state.monitor = monitorSelect.value;
  savePlacement();
});

hotkeyBtn.addEventListener('click', () => {
  if (recording) cancelRecording();
  else startRecording();
});

window.addEventListener('blur', () => {
  if (recording) cancelRecording();
});

document.getElementById('close').addEventListener('click', () => getCurrentWindow().close());

window.addEventListener('keydown', (e) => {
  if (recording) return;
  if (e.key === 'Escape') {
    e.preventDefault();
    getCurrentWindow().close();
    return;
  }
  if ((e.ctrlKey || e.metaKey) && e.code === 'KeyF' && !e.altKey && !e.shiftKey) {
    e.preventDefault();
    search.focus();
    search.select();
  }
});

async function load() {
  try {
    const settings = await invoke('get_settings');
    state = {
      hotkey: settings.hotkey,
      screen: settings.screen,
      monitor: settings.monitor,
      position: settings.position,
    };
    if (settings.version) versionEl.textContent = `v${settings.version}`;
  } catch (err) {
    console.error('Не удалось загрузить настройки:', err);
  }
  try {
    monitors = await invoke('list_monitors');
  } catch (err) {
    console.error('Не удалось получить список мониторов:', err);
  }
  renderControls();
}

render();
load();
