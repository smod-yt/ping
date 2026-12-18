const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;
const { listen } = window.__TAURI__.event;

const CATEGORIES = {
  window: {
    title: 'Окно и экран',
    description: 'Экран вызова, положение окна и защита от случайного закрытия.',
    keywords: [
      'экран', 'монитор', 'дисплей', 'основной', 'активный', 'курсор', 'вручную', 'вызов',
      'положение', 'позиция', 'центр', 'выше', 'ниже', 'верхний', 'нижний', 'левый', 'правый', 'угол',
      'закрытие', 'закрыть', 'случайное', 'защита', 'подтверждение',
    ],
  },
  input: {
    title: 'Ввод',
    description: 'Горячая клавиша, режим калькулятора и голосовой ввод.',
    keywords: [
      'ввод', 'горячая', 'клавиша', 'клавиши', 'сочетание', 'hotkey', 'ctrl', 'space',
      'калькулятор', 'вычисление', 'арифметика', 'математика', 'голос', 'голосовой', 'микрофон', 'диктовка', 'речь',
    ],
  },
  startup: {
    title: 'Запуск',
    description: 'Автозапуск приложения вместе с системой.',
    keywords: [
      'запуск', 'автозапуск', 'автозагрузка', 'старт', 'система', 'windows', 'трей',
      'startup', 'autostart', 'boot', 'launch',
    ],
  },
  appearance: {
    title: 'Внешний вид',
    description: 'Кастомизация: цвета, размеры и шрифты интерфейса.',
    keywords: ['кастомизация', 'цвет', 'цвета', 'размер', 'размеры', 'шрифт', 'шрифты', 'тема', 'оформление'],
  },
  language: {
    title: 'Локализация',
    description: 'Язык голосового ввода (распознавания речи).',
    keywords: [
      'локализация', 'язык', 'язык интерфейса', 'голосовой ввод', 'распознавание речи',
      'диктовка', 'перевод', 'voice', 'language', 'speech', 'locale',
    ],
  },
  providers: {
    title: 'Провайдеры и модели',
    description: 'Провайдеры, API-ключи и модели для ответов.',
    keywords: ['провайдер', 'провайдеры', 'модель', 'модели', 'api', 'ключ', 'openrouter', 'openai', 'anthropic'],
  },
};

const SETTING_KEYWORDS = {
  screen: ['экран', 'монитор', 'дисплей', 'основной', 'активный', 'курсор', 'выбранный', 'вызов'],
  position: ['положение', 'позиция', 'центр', 'верх', 'низ', 'угол', 'схема', 'окно'],
  close_protection: [
    'закрытие', 'закрыть', 'закрывать', 'случайное', 'защита', 'подтверждение', 'повторите',
    'esc', 'клик', 'фокус', 'уровень', 'ползунок', 'выключено', 'ввод', 'генерация', 'ответ',
    'draft', 'close', 'protection',
  ],
  hotkey: ['горячая', 'клавиша', 'клавиши', 'сочетание', 'комбинация', 'hotkey', 'ctrl', 'space'],
  calculator: ['калькулятор', 'вычисление', 'арифметика', 'математика', 'выражение', 'результат', 'calc', 'calculator'],
  voice: ['голос', 'голосовой', 'микрофон', 'диктовка', 'речь', 'распознавание', 'voice', 'mic', 'speech'],
  voice_language: ['язык', 'голосовой', 'голос', 'диктовка', 'речь', 'распознавание', 'speech', 'voice', 'language', 'locale', 'локализация'],
  autostart: ['автозапуск', 'автозагрузка', 'запуск', 'старт', 'система', 'windows', 'трей', 'startup', 'autostart', 'boot', 'launch'],
};

// Static BCP-47 tags for the Web Speech API; popular languages first. [code, label, extra search words]
const VOICE_LANGUAGES = [
  ['', 'Системный язык', 'system auto автоматически системный'],
  ['ru-RU', 'Русский', 'russian'],
  ['en-US', 'Английский (США)', 'english usa american'],
  ['en-GB', 'Английский (Великобритания)', 'english british uk'],
  ['zh-CN', 'Китайский (упрощённый)', 'chinese mandarin simplified'],
  ['es-ES', 'Испанский (Испания)', 'spanish spain'],
  ['es-MX', 'Испанский (Мексика)', 'spanish mexico'],
  ['hi-IN', 'Хинди', 'hindi'],
  ['ar-SA', 'Арабский', 'arabic'],
  ['pt-BR', 'Португальский (Бразилия)', 'portuguese brazil'],
  ['bn-BD', 'Бенгальский', 'bengali bangla бенгали'],
  ['fr-FR', 'Французский', 'french'],
  ['de-DE', 'Немецкий', 'german'],
  ['ja-JP', 'Японский', 'japanese'],
  ['ko-KR', 'Корейский', 'korean'],
  ['it-IT', 'Итальянский', 'italian'],
  ['tr-TR', 'Турецкий', 'turkish'],
  ['uk-UA', 'Украинский', 'ukrainian'],
  ['pl-PL', 'Польский', 'polish'],
  ['vi-VN', 'Вьетнамский', 'vietnamese'],
  ['id-ID', 'Индонезийский', 'indonesian'],
  ['nl-NL', 'Нидерландский', 'dutch голландский'],
  ['th-TH', 'Тайский', 'thai'],
  ['fa-IR', 'Персидский', 'persian farsi фарси'],
  ['ur-PK', 'Урду', 'urdu'],
  ['kk-KZ', 'Казахский', 'kazakh'],
  ['az-AZ', 'Азербайджанский', 'azerbaijani'],
  ['pt-PT', 'Португальский (Португалия)', 'portuguese portugal'],
  ['es-AR', 'Испанский (Аргентина)', 'spanish argentina'],
  ['es-CO', 'Испанский (Колумбия)', 'spanish colombia'],
  ['es-CL', 'Испанский (Чили)', 'spanish chile'],
  ['es-PE', 'Испанский (Перу)', 'spanish peru'],
  ['es-US', 'Испанский (США)', 'spanish usa'],
  ['en-AU', 'Английский (Австралия)', 'english australia'],
  ['en-CA', 'Английский (Канада)', 'english canada'],
  ['en-IN', 'Английский (Индия)', 'english india'],
  ['en-NZ', 'Английский (Новая Зеландия)', 'english new zealand'],
  ['en-ZA', 'Английский (ЮАР)', 'english south africa'],
  ['en-IE', 'Английский (Ирландия)', 'english ireland'],
  ['en-SG', 'Английский (Сингапур)', 'english singapore'],
  ['en-PH', 'Английский (Филиппины)', 'english philippines'],
  ['en-NG', 'Английский (Нигерия)', 'english nigeria'],
  ['en-KE', 'Английский (Кения)', 'english kenya'],
  ['en-TZ', 'Английский (Танзания)', 'english tanzania'],
  ['en-GH', 'Английский (Гана)', 'english ghana'],
  ['fr-CA', 'Французский (Канада)', 'french canada'],
  ['de-AT', 'Немецкий (Австрия)', 'german austria'],
  ['de-CH', 'Немецкий (Швейцария)', 'german switzerland'],
  ['it-CH', 'Итальянский (Швейцария)', 'italian switzerland'],
  ['zh-TW', 'Китайский (традиционный)', 'chinese taiwan traditional'],
  ['zh-HK', 'Китайский (Гонконг)', 'chinese hong kong'],
  ['af-ZA', 'Африкаанс', 'afrikaans'],
  ['am-ET', 'Амхарский', 'amharic'],
  ['hy-AM', 'Армянский', 'armenian'],
  ['sq-AL', 'Албанский', 'albanian'],
  ['eu-ES', 'Баскский', 'basque'],
  ['be-BY', 'Белорусский', 'belarusian'],
  ['bg-BG', 'Болгарский', 'bulgarian'],
  ['my-MM', 'Бирманский', 'burmese'],
  ['bs-BA', 'Боснийский', 'bosnian'],
  ['cy-GB', 'Валлийский', 'welsh'],
  ['hu-HU', 'Венгерский', 'hungarian'],
  ['gl-ES', 'Галисийский', 'galician'],
  ['el-GR', 'Греческий', 'greek'],
  ['ka-GE', 'Грузинский', 'georgian'],
  ['da-DK', 'Датский', 'danish'],
  ['zu-ZA', 'Зулу', 'zulu'],
  ['he-IL', 'Иврит', 'hebrew'],
  ['ga-IE', 'Ирландский', 'irish'],
  ['is-IS', 'Исландский', 'icelandic'],
  ['es-BO', 'Испанский (Боливия)', 'spanish bolivia'],
  ['es-CR', 'Испанский (Коста-Рика)', 'spanish costa rica'],
  ['es-DO', 'Испанский (Доминикана)', 'spanish dominican'],
  ['es-EC', 'Испанский (Эквадор)', 'spanish ecuador'],
  ['es-SV', 'Испанский (Сальвадор)', 'spanish el salvador'],
  ['es-GT', 'Испанский (Гватемала)', 'spanish guatemala'],
  ['es-HN', 'Испанский (Гондурас)', 'spanish honduras'],
  ['es-NI', 'Испанский (Никарагуа)', 'spanish nicaragua'],
  ['es-PA', 'Испанский (Панама)', 'spanish panama'],
  ['es-PY', 'Испанский (Парагвай)', 'spanish paraguay'],
  ['es-PR', 'Испанский (Пуэрто-Рико)', 'spanish puerto rico'],
  ['es-UY', 'Испанский (Уругвай)', 'spanish uruguay'],
  ['es-VE', 'Испанский (Венесуэла)', 'spanish venezuela'],
  ['kn-IN', 'Каннада', 'kannada'],
  ['ca-ES', 'Каталонский', 'catalan'],
  ['km-KH', 'Кхмерский', 'khmer'],
  ['lo-LA', 'Лаосский', 'lao'],
  ['lv-LV', 'Латышский', 'latvian'],
  ['lt-LT', 'Литовский', 'lithuanian'],
  ['ms-MY', 'Малайский', 'malay малайзийский'],
  ['ml-IN', 'Малаялам', 'malayalam'],
  ['mr-IN', 'Маратхи', 'marathi'],
  ['mk-MK', 'Македонский', 'macedonian'],
  ['mt-MT', 'Мальтийский', 'maltese'],
  ['mn-MN', 'Монгольский', 'mongolian'],
  ['ne-NP', 'Непальский', 'nepali'],
  ['nb-NO', 'Норвежский', 'norwegian'],
  ['pa-IN', 'Панджаби', 'punjabi'],
  ['ro-RO', 'Румынский', 'romanian'],
  ['sr-RS', 'Сербский', 'serbian'],
  ['si-LK', 'Сингальский', 'sinhala'],
  ['sk-SK', 'Словацкий', 'slovak'],
  ['sl-SI', 'Словенский', 'slovenian'],
  ['sw-KE', 'Суахили (Кения)', 'swahili kenya'],
  ['sw-TZ', 'Суахили (Танзания)', 'swahili tanzania'],
  ['ta-IN', 'Тамильский (Индия)', 'tamil india'],
  ['ta-MY', 'Тамильский (Малайзия)', 'tamil malaysia'],
  ['ta-SG', 'Тамильский (Сингапур)', 'tamil singapore'],
  ['ta-LK', 'Тамильский (Шри-Ланка)', 'tamil sri lanka'],
  ['te-IN', 'Телугу', 'telugu'],
  ['fil-PH', 'Филиппинский', 'filipino tagalog тагальский'],
  ['fi-FI', 'Финский', 'finnish'],
  ['cs-CZ', 'Чешский', 'czech'],
  ['jv-ID', 'Яванский', 'javanese'],
  ['et-EE', 'Эстонский', 'estonian'],
  ['uz-UZ', 'Узбекский', 'uzbek'],
  ['hr-HR', 'Хорватский', 'croatian'],
  ['gu-IN', 'Гуджарати', 'gujarati'],
  ['su-ID', 'Сунданский', 'sundanese'],
];

const VOICE_LANGUAGE_SEARCH = VOICE_LANGUAGES.map(([code, name, extra]) => `${name} ${code} ${extra}`)
  .join(' ')
  .toLowerCase();

const SPEECH_SUPPORTED = Boolean(window.SpeechRecognition || window.webkitSpeechRecognition);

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

const CLOSE_PROTECTION = {
  1: { name: 'Выключено', desc: 'Подтверждение не запрашивается — окно закрывается сразу.' },
  2: { name: 'Ввод', desc: 'Защита при неотправленном тексте и голосовом вводе.' },
  3: { name: 'Генерация ответа', desc: 'Включает ввод и защиту, пока генерируется ответ.' },
  4: { name: 'Готовый ответ', desc: 'Включает ввод, генерацию и защиту, когда ответ уже готов.' },
};

const buttons = [...document.querySelectorAll('.cat')];
const settingGroups = [...document.querySelectorAll('.setting-group[data-setting]')];
const search = document.getElementById('search');
const catTitle = document.getElementById('cat-title');
const catDesc = document.getElementById('cat-desc');
const catEmpty = document.getElementById('cat-empty');
const settingGroupsContainer = document.getElementById('setting-groups');
const calculatorToggle = document.getElementById('calculator-toggle');
const calculatorState = document.getElementById('calculator-state');
const voiceToggle = document.getElementById('voice-toggle');
const voiceState = document.getElementById('voice-state');
const voiceUnavailable = document.getElementById('voice-unavailable');
const autostartToggle = document.getElementById('autostart-toggle');
const autostartState = document.getElementById('autostart-state');
const autostartError = document.getElementById('autostart-error');
const langPicker = document.getElementById('voice-lang-picker');
const langInput = document.getElementById('voice-lang-input');
const langToggle = document.getElementById('voice-lang-toggle');
const langDropdown = document.getElementById('voice-lang-dropdown');
const langList = document.getElementById('voice-lang-list');
const langEmpty = document.getElementById('voice-lang-empty');
const langError = document.getElementById('voice-lang-error');
const langUnavailable = document.getElementById('voice-lang-unavailable');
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
const cpRoot = document.getElementById('close-protection');
const cpTrack = document.getElementById('cp-track');
const cpFill = document.getElementById('cp-fill');
const cpThumb = document.getElementById('cp-thumb');
const cpLevel = document.getElementById('cp-level');
const cpName = document.getElementById('cp-name');
const cpDesc = document.getElementById('cp-desc');
const cpDots = [...cpTrack.querySelectorAll('.level-dot')];
const cpLabels = [...document.querySelectorAll('#cp-labels span')];

let activeId = 'window';
let state = {
  hotkey: 'Ctrl+Space',
  screen: 'primary',
  monitor: '',
  position: 'center-below',
  calculator: true,
  voiceInput: true,
  voiceLanguage: '',
  closeProtection: 3,
  autostart: false,
};
let monitors = [];
let recording = false;
let suspendReady = Promise.resolve();
let cpDragging = false;
let cpPointerId = null;
let cpRaw = 2;
let voiceLanguageOptions = [];
let langOpen = false;
let langQuery = '';
let langActive = null;
let langScrollDragging = false;

function tokensOf(query) {
  return query.toLowerCase().split(/\s+/).filter(Boolean);
}

function matchesTokens(haystack, tokens) {
  return tokens.every((token) => haystack.includes(token));
}

function matchesCategory(id, tokens) {
  const cat = CATEGORIES[id];
  return matchesTokens([cat.title, cat.description, ...cat.keywords].join(' ').toLowerCase(), tokens);
}

function matchesSetting(group, tokens) {
  const title = group.querySelector('.setting-title')?.textContent || '';
  const hint = group.querySelector('.setting-hint')?.textContent || '';
  const keywords = SETTING_KEYWORDS[group.dataset.setting] || [];
  let haystack = [title, hint, ...keywords].join(' ');
  if (group.dataset.setting === 'voice_language') haystack += ' ' + VOICE_LANGUAGE_SEARCH;
  return matchesTokens(haystack.toLowerCase(), tokens);
}

function groupsOf(id) {
  return settingGroups.filter((group) => group.dataset.cat === id);
}

function render() {
  const query = search.value.trim();
  const tokens = tokensOf(query);
  const matchedGroups = new Map();
  const visible = buttons.filter((btn) => {
    const id = btn.dataset.cat;
    const own = groupsOf(id);
    const catMatch = matchesCategory(id, tokens);
    if (!tokens.length) {
      matchedGroups.set(id, own);
      return true;
    }
    const settingsMatch = own.filter((group) => matchesSetting(group, tokens));
    const matched = catMatch && !settingsMatch.length ? own : settingsMatch;
    matchedGroups.set(id, matched);
    return catMatch || matched.length > 0;
  });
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
    const shown = matchedGroups.get(activeId) || [];
    settingGroups.forEach((group) => {
      group.hidden = !shown.includes(group);
    });
    const hasControls = shown.length > 0;
    settingGroupsContainer.hidden = !hasControls;
    catEmpty.hidden = hasControls;
    catEmpty.textContent = EMPTY_TEXT;
  } else {
    catTitle.textContent = NOT_FOUND_TITLE;
    catDesc.textContent = NOT_FOUND_DESC;
    settingGroupsContainer.hidden = true;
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
  calculatorToggle.checked = state.calculator;
  calculatorState.textContent = state.calculator ? 'Включён' : 'Выключен';
  voiceToggle.disabled = !SPEECH_SUPPORTED;
  const voiceOn = SPEECH_SUPPORTED && state.voiceInput;
  voiceToggle.checked = voiceOn;
  voiceState.textContent = !SPEECH_SUPPORTED ? 'Недоступно' : voiceOn ? 'Включён' : 'Выключен';
  voiceUnavailable.hidden = SPEECH_SUPPORTED;
  renderCloseProtection();
  autostartToggle.checked = state.autostart;
  autostartState.textContent = state.autostart ? 'Включён' : 'Выключен';
  langInput.disabled = !SPEECH_SUPPORTED;
  langToggle.disabled = !SPEECH_SUPPORTED;
  langUnavailable.hidden = SPEECH_SUPPORTED;
  if (!SPEECH_SUPPORTED) closeLangDropdown();
  if (document.activeElement !== langInput) syncVoiceLanguageInput();
  renderVoiceLanguages();
}

function voiceLanguageByCode(code) {
  return voiceLanguageOptions.find((lang) => lang.code === code) || null;
}

function visibleVoiceLanguages() {
  return voiceLanguageOptions.filter((lang) => !lang.el.hidden);
}

function syncVoiceLanguageInput() {
  const selected = voiceLanguageByCode(state.voiceLanguage);
  langInput.value = selected ? selected.name : '';
}

function showLangError(message) {
  langError.hidden = !message;
  langError.textContent = message || '';
}

function renderVoiceLanguages() {
  const tokens = tokensOf(langQuery);
  let shown = 0;
  voiceLanguageOptions.forEach((lang) => {
    const match = matchesTokens(lang.search, tokens);
    lang.el.hidden = !match;
    lang.el.setAttribute('aria-selected', String(lang.code === state.voiceLanguage));
    if (match) shown += 1;
  });
  langEmpty.hidden = shown > 0;
  if (langActive && langActive.el.hidden) setActiveVoiceLanguage(null);
}

function scrollVoiceLanguageIntoView(el) {
  const top = el.offsetTop;
  const bottom = top + el.offsetHeight;
  if (top < langList.scrollTop) langList.scrollTop = top;
  else if (bottom > langList.scrollTop + langList.clientHeight) {
    langList.scrollTop = bottom - langList.clientHeight;
  }
}

function setActiveVoiceLanguage(lang) {
  langActive = lang;
  voiceLanguageOptions.forEach((option) => {
    option.el.classList.toggle('active', option === lang);
  });
  if (lang) {
    langInput.setAttribute('aria-activedescendant', lang.el.id);
    scrollVoiceLanguageIntoView(lang.el);
  } else {
    langInput.removeAttribute('aria-activedescendant');
  }
}

function showLangDropdown() {
  if (langOpen || !SPEECH_SUPPORTED) return;
  langOpen = true;
  langPicker.classList.add('open');
  langInput.setAttribute('aria-expanded', 'true');
  langToggle.setAttribute('aria-label', 'Скрыть список языков');
  langDropdown.hidden = false;
}

function openLangDropdown() {
  if (!SPEECH_SUPPORTED) return;
  langQuery = '';
  setActiveVoiceLanguage(null);
  showLangDropdown();
  renderVoiceLanguages();
  const selected = voiceLanguageByCode(state.voiceLanguage);
  if (selected) scrollVoiceLanguageIntoView(selected.el);
}

function closeLangDropdown() {
  if (!langOpen) return;
  langOpen = false;
  langQuery = '';
  langPicker.classList.remove('open');
  langInput.setAttribute('aria-expanded', 'false');
  langToggle.setAttribute('aria-label', 'Открыть список языков');
  langDropdown.hidden = true;
  setActiveVoiceLanguage(null);
  renderVoiceLanguages();
}

function addVoiceLanguage(code, name, extra) {
  const option = document.createElement('div');
  option.className = 'lang-option';
  option.id = `voice-lang-opt-${voiceLanguageOptions.length}`;
  option.setAttribute('role', 'option');
  option.setAttribute('aria-selected', 'false');
  option.dataset.code = code;
  const search = `${name} ${code} ${extra}`.toLowerCase();
  option.dataset.search = search;
  const text = document.createElement('span');
  text.className = 'lang-name';
  text.textContent = name;
  option.append(text);
  if (code) {
    const codeText = document.createElement('span');
    codeText.className = 'lang-code';
    codeText.textContent = code;
    option.append(codeText);
  }
  langList.append(option);
  voiceLanguageOptions.push({ code, name, search, el: option });
}

function findVoiceLanguage(value) {
  const raw = value.trim().toLowerCase();
  if (!raw) return null;
  return (
    voiceLanguageOptions.find(
      (lang) => lang.name.toLowerCase() === raw || (lang.code && lang.code.toLowerCase() === raw),
    ) || null
  );
}

function selectVoiceLanguage(code) {
  const lang = voiceLanguageByCode(code);
  if (!lang) return false;
  const changed = code !== state.voiceLanguage;
  state.voiceLanguage = code;
  syncVoiceLanguageInput();
  showLangError('');
  closeLangDropdown();
  renderVoiceLanguages();
  if (changed) saveInput();
  return true;
}

function commitVoiceLanguageInput() {
  const raw = langInput.value.trim();
  if (!raw) {
    showLangError('Поле не может быть пустым. Выберите язык из списка.');
    syncVoiceLanguageInput();
    closeLangDropdown();
    return;
  }
  const visible = visibleVoiceLanguages();
  const lang = findVoiceLanguage(raw) || (visible.length === 1 ? visible[0] : null);
  if (lang) {
    selectVoiceLanguage(lang.code);
    return;
  }
  showLangError('Язык не найден. Выберите язык из списка.');
  syncVoiceLanguageInput();
  closeLangDropdown();
}

function buildVoiceLanguages() {
  VOICE_LANGUAGES.forEach(([code, name, extra]) => addVoiceLanguage(code, name, extra));
  langInput.addEventListener('focus', () => {
    if (langOpen) return;
    langInput.select();
    openLangDropdown();
  });
  langInput.addEventListener('input', () => {
    showLangError('');
    showLangDropdown();
    langQuery = langInput.value;
    setActiveVoiceLanguage(null);
    renderVoiceLanguages();
  });
  langInput.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      if (!langOpen) openLangDropdown();
      const items = visibleVoiceLanguages();
      if (!items.length) return;
      const current = items.indexOf(langActive);
      const next =
        e.key === 'ArrowDown'
          ? current < 0
            ? 0
            : (current + 1) % items.length
          : current < 0
            ? items.length - 1
            : (current - 1 + items.length) % items.length;
      setActiveVoiceLanguage(items[next]);
      return;
    }
    if (e.key === 'Enter') {
      if (!langOpen) return;
      e.preventDefault();
      e.stopPropagation();
      if (langActive) {
        selectVoiceLanguage(langActive.code);
        return;
      }
      const raw = langInput.value.trim();
      const lang = raw ? findVoiceLanguage(raw) : null;
      if (lang) {
        selectVoiceLanguage(lang.code);
        return;
      }
      if (raw) {
        const visible = visibleVoiceLanguages();
        if (visible.length === 1) {
          selectVoiceLanguage(visible[0].code);
          return;
        }
        showLangError('Язык не найден. Выберите язык из списка.');
      } else {
        showLangError('Поле не может быть пустым. Выберите язык из списка.');
      }
      return;
    }
    if (e.key === 'Escape') {
      if (!langOpen) return;
      e.preventDefault();
      e.stopPropagation();
      closeLangDropdown();
      syncVoiceLanguageInput();
      showLangError('');
      return;
    }
    if (e.key === 'Tab') {
      closeLangDropdown();
    }
  });
  langInput.addEventListener('blur', () => {
    if (langScrollDragging) {
      setTimeout(() => {
        if (langScrollDragging || document.activeElement === langInput) return;
        commitVoiceLanguageInput();
      });
      return;
    }
    if (langOpen || langInput.value !== (voiceLanguageByCode(state.voiceLanguage)?.name || '')) {
      commitVoiceLanguageInput();
    }
  });
  langList.addEventListener('mousedown', (e) => {
    if (e.target.closest('.lang-option')) {
      e.preventDefault();
      return;
    }
    langScrollDragging = true;
  });
  window.addEventListener('mouseup', () => {
    if (!langScrollDragging) return;
    langScrollDragging = false;
    if (langOpen) langInput.focus({ preventScroll: true });
  });
  langList.addEventListener('click', (e) => {
    const option = e.target.closest('.lang-option');
    if (!option || option.hidden) return;
    const lang = voiceLanguageOptions.find((item) => item.el === option);
    if (lang) selectVoiceLanguage(lang.code);
  });
  langToggle.addEventListener('mousedown', (e) => e.preventDefault());
  langToggle.addEventListener('click', () => {
    if (!SPEECH_SUPPORTED) return;
    if (langOpen) {
      closeLangDropdown();
      syncVoiceLanguageInput();
      return;
    }
    if (document.activeElement !== langInput) langInput.focus({ preventScroll: true });
    else openLangDropdown();
  });
}

function saveInput() {
  invoke('set_input', {
    calculator: state.calculator,
    voiceInput: SPEECH_SUPPORTED && state.voiceInput,
    voiceLanguage: state.voiceLanguage,
  }).catch((err) => console.error('Не удалось сохранить настройки ввода:', err));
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

function renderCloseProtection() {
  const level = Math.min(4, Math.max(1, Math.round(Number(state.closeProtection) || 3)));
  state.closeProtection = level;
  const info = CLOSE_PROTECTION[level];
  cpLevel.textContent = `Уровень ${level}`;
  cpName.textContent = info.name;
  cpDesc.textContent = info.desc;
  cpTrack.setAttribute('aria-valuenow', String(level));
  cpTrack.setAttribute('aria-valuetext', `Уровень ${level} — ${info.name}`);
  setCloseSliderMarks(level);
  if (!cpDragging) setCloseSliderPos(level - 1);
}

function commitCloseProtection(level) {
  const next = Math.min(4, Math.max(1, Math.round(level)));
  const changed = next !== state.closeProtection;
  state.closeProtection = next;
  renderCloseProtection();
  if (changed) {
    invoke('set_close_protection', { level: next }).catch((err) =>
      console.error('Не удалось сохранить защиту от закрытия:', err),
    );
  }
}

function closeRawFromX(clientX) {
  const rect = cpTrack.getBoundingClientRect();
  const t = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
  return t * 3;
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
  if (cancelled) renderCloseProtection();
  else commitCloseProtection(Math.round(cpRaw) + 1);
}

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
  if (cpDragging && e.pointerId === cpPointerId) endCloseDrag(true);
});
cpTrack.addEventListener('keydown', (e) => {
  let next = state.closeProtection;
  if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next += 1;
  else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next -= 1;
  else if (e.key === 'Home') next = 1;
  else if (e.key === 'End') next = 4;
  else return;
  e.preventDefault();
  commitCloseProtection(next);
});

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

calculatorToggle.addEventListener('change', () => {
  state.calculator = calculatorToggle.checked;
  renderControls();
  saveInput();
});

voiceToggle.addEventListener('change', () => {
  if (!SPEECH_SUPPORTED) return;
  state.voiceInput = voiceToggle.checked;
  renderControls();
  saveInput();
});

autostartToggle.addEventListener('change', async () => {
  autostartToggle.disabled = true;
  autostartError.hidden = true;
  try {
    state.autostart = await invoke('set_autostart', { enabled: autostartToggle.checked });
  } catch (err) {
    autostartError.textContent = String(err);
    autostartError.hidden = false;
  }
  autostartToggle.disabled = false;
  renderControls();
});

listen('ping:autostart', (event) => {
  state.autostart = event.payload === true;
  renderControls();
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
      calculator: settings.calculator !== false,
      voiceInput: settings.voice_input !== false,
      voiceLanguage: settings.voice_language || '',
      closeProtection: Number(settings.close_protection) || 3,
      autostart: settings.autostart === true,
    };
    if (state.voiceLanguage && !VOICE_LANGUAGES.some(([code]) => code === state.voiceLanguage)) {
      addVoiceLanguage(state.voiceLanguage, state.voiceLanguage, '');
    }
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

buildVoiceLanguages();
render();
load();
