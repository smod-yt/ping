const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;
const { listen } = window.__TAURI__.event;

const t = I18n.t;

const CATEGORIES = {
  window: {
    titleKey: 'cat.window.title',
    descKey: 'cat.window.desc',
    keywords: [
      'экран', 'монитор', 'дисплей', 'основной', 'активный', 'курсор', 'вручную', 'вызов',
      'положение', 'позиция', 'центр', 'выше', 'ниже', 'верхний', 'нижний', 'левый', 'правый', 'угол',
      'закрытие', 'закрыть', 'случайное', 'защита', 'подтверждение',
      'screen', 'monitor', 'display', 'position', 'close', 'protection',
    ],
  },
  input: {
    titleKey: 'cat.input.title',
    descKey: 'cat.input.desc',
    keywords: [
      'ввод', 'горячая', 'клавиша', 'клавиши', 'сочетание', 'hotkey', 'ctrl', 'space',
      'калькулятор', 'вычисление', 'арифметика', 'математика', 'голос', 'голосовой', 'микрофон', 'диктовка', 'речь',
      'input', 'calculator', 'voice', 'microphone', 'speech',
    ],
  },
  startup: {
    titleKey: 'cat.startup.title',
    descKey: 'cat.startup.desc',
    keywords: [
      'запуск', 'автозапуск', 'автозагрузка', 'старт', 'система', 'windows', 'трей',
      'startup', 'autostart', 'boot', 'launch',
    ],
  },
  appearance: {
    titleKey: 'cat.appearance.title',
    descKey: 'cat.appearance.desc',
    keywords: [
      'кастомизация', 'цвет', 'цвета', 'фон', 'размер', 'размеры', 'ширина', 'высота', 'отступ', 'отступы',
      'шрифт', 'шрифты', 'код', 'контраст', 'читаемость', 'тема', 'темы', 'оформление', 'dpi',
      'appearance', 'color', 'background', 'size', 'width', 'height', 'spacing', 'font', 'code', 'contrast',
      'theme', 'themes', 'window',
    ],
  },
  language: {
    titleKey: 'cat.language.title',
    descKey: 'cat.language.desc',
    keywords: [
      'локализация', 'язык', 'язык интерфейса', 'голосовой ввод', 'распознавание речи',
      'диктовка', 'перевод', 'файл', 'json', 'папка', 'удалить', 'drag', 'drop',
      'voice', 'language', 'interface language', 'speech', 'locale', 'localization',
      'file', 'folder', 'delete', 'translation',
    ],
  },
  providers: {
    titleKey: 'cat.providers.title',
    descKey: 'cat.providers.desc',
    keywords: ['провайдер', 'провайдеры', 'модель', 'модели', 'api', 'ключ', 'openrouter', 'openai', 'anthropic', 'providers', 'models'],
  },
};

const SETTING_KEYWORDS = {
  screen: ['экран', 'монитор', 'дисплей', 'основной', 'активный', 'курсор', 'выбранный', 'вызов', 'screen', 'monitor', 'display'],
  position: ['положение', 'позиция', 'центр', 'верх', 'низ', 'угол', 'схема', 'окно', 'position', 'center', 'corner'],
  close_protection: [
    'закрытие', 'закрыть', 'закрывать', 'случайное', 'защита', 'подтверждение', 'повторите',
    'esc', 'клик', 'фокус', 'уровень', 'ползунок', 'выключено', 'ввод', 'генерация', 'ответ',
    'draft', 'close', 'protection', 'generation', 'answer',
  ],
  hotkey: ['горячая', 'клавиша', 'клавиши', 'сочетание', 'комбинация', 'hotkey', 'ctrl', 'space', 'shortcut'],
  calculator: ['калькулятор', 'вычисление', 'арифметика', 'математика', 'выражение', 'результат', 'calc', 'calculator'],
  voice: ['голос', 'голосовой', 'микрофон', 'диктовка', 'речь', 'распознавание', 'voice', 'mic', 'speech'],
  voice_language: ['язык', 'голосовой', 'голос', 'диктовка', 'речь', 'распознавание', 'speech', 'voice', 'language', 'locale', 'локализация'],
  ui_language: [
    'язык', 'интерфейс', 'локализация', 'перевод', 'файл', 'папка', 'добавить', 'удалить',
    'язык интерфейса', 'language', 'interface', 'localization', 'translation', 'locale', 'file', 'folder', 'delete', 'drop',
  ],
  autostart: ['автозапуск', 'автозагрузка', 'запуск', 'старт', 'система', 'windows', 'трей', 'startup', 'autostart', 'boot', 'launch'],
  theme: [
    'тема', 'темы', 'цвет', 'цвета', 'фон', 'шрифт', 'шрифты', 'размер', 'размеры', 'ширина', 'высота',
    'отступ', 'отступы', 'окно', 'код', 'контраст', 'читаемость', 'theme', 'themes', 'color', 'background',
    'font', 'size', 'width', 'height', 'spacing', 'window', 'code', 'contrast', 'jsonc',
  ],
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

const SPEECH_SUPPORTED = Boolean(window.SpeechRecognition || window.webkitSpeechRecognition);

const POSITION_KEYS = {
  'center-below': 'position.center_below',
  'center-above': 'position.center_above',
  'top-center': 'position.top_center',
  'bottom-center': 'position.bottom_center',
  'top-left': 'position.top_left',
  'top-right': 'position.top_right',
  'bottom-left': 'position.bottom_left',
  'bottom-right': 'position.bottom_right',
};

const CLOSE_PROTECTION = {
  1: { nameKey: 'settings.close_protection.level_1.name', descKey: 'settings.close_protection.level_1.desc' },
  2: { nameKey: 'settings.close_protection.level_2.name', descKey: 'settings.close_protection.level_2.desc' },
  3: { nameKey: 'settings.close_protection.level_3.name', descKey: 'settings.close_protection.level_3.desc' },
  4: { nameKey: 'settings.close_protection.level_4.name', descKey: 'settings.close_protection.level_4.desc' },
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
const uiLangList = document.getElementById('ui-lang-list');
const uiLangError = document.getElementById('ui-lang-error');
const uiLangDrop = document.getElementById('ui-lang-drop');
const uiLangStatus = document.getElementById('ui-lang-status');
const openLangFolder = document.getElementById('open-lang-folder');
const createLangTemplate = document.getElementById('create-lang-template');
const langMenu = document.getElementById('lang-menu');
const themeList = document.getElementById('theme-list');
const themeError = document.getElementById('theme-error');
const themeDrop = document.getElementById('theme-drop');
const themeStatus = document.getElementById('theme-status');
const openThemeFolder = document.getElementById('open-theme-folder');
const createThemeTemplate = document.getElementById('create-theme-template');
const themeMenu = document.getElementById('theme-menu');
const confirmModal = document.getElementById('confirm-modal');
const confirmTitle = document.getElementById('confirm-title');
const confirmText = document.getElementById('confirm-text');
const confirmCancel = document.getElementById('confirm-cancel');
const confirmAccept = document.getElementById('confirm-accept');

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
  uiLanguage: '',
  theme: 'builtin:dark',
  autostart: false,
};
let monitors = [];
let languages = [];
let themes = [];
let expandedMissing = new Set();
let expandedThemeWarnings = new Set();
let confirmResolver = null;
let langMenuEntryId = null;
let themeMenuEntryId = null;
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
  return matchesTokens(
    [t(cat.titleKey), t(cat.descKey), ...cat.keywords].join(' ').toLowerCase(),
    tokens,
  );
}

function matchesSetting(group, tokens) {
  const title = group.querySelector('.setting-title')?.textContent || '';
  const hint = group.querySelector('.setting-hint')?.textContent || '';
  const keywords = SETTING_KEYWORDS[group.dataset.setting] || [];
  let haystack = [title, hint, ...keywords].join(' ');
  if (group.dataset.setting === 'voice_language') {
    haystack += ' ' + voiceLanguageOptions.map((lang) => lang.search).join(' ');
  }
  if (group.dataset.setting === 'ui_language') {
    haystack += ' ' + languages.map((lang) => `${lang.name} ${lang.code}`).join(' ');
  }
  if (group.dataset.setting === 'theme') {
    haystack += ' ' + themes.map((theme) => `${theme.name} ${theme.id}`).join(' ');
  }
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
    catTitle.textContent = t(cat.titleKey);
    catDesc.textContent = t(cat.descKey);
    const shown = matchedGroups.get(activeId) || [];
    settingGroups.forEach((group) => {
      group.hidden = !shown.includes(group);
    });
    const hasControls = shown.length > 0;
    settingGroupsContainer.hidden = !hasControls;
    catEmpty.hidden = hasControls;
    catEmpty.textContent = t('settings.empty');
  } else {
    catTitle.textContent = t('settings.not_found_title');
    catDesc.textContent = t('settings.not_found_desc');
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
  const position = POSITION_KEYS[state.position] ? state.position : 'center-below';
  screenMap.dataset.position = position;
  positionCurrent.textContent = t(POSITION_KEYS[position]);
  monitorField.hidden = state.screen !== 'custom';
  monitorSelect.innerHTML = '';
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
  if (!monitors.some((monitor) => monitor.id === state.monitor) && monitors.length) {
    state.monitor = monitors[0].id;
  }
  monitorSelect.value = state.monitor;
  renderHotkey();
  calculatorToggle.checked = state.calculator;
  calculatorState.textContent = state.calculator ? t('settings.calculator.on') : t('settings.calculator.off');
  voiceToggle.disabled = !SPEECH_SUPPORTED;
  const voiceOn = SPEECH_SUPPORTED && state.voiceInput;
  voiceToggle.checked = voiceOn;
  voiceState.textContent = !SPEECH_SUPPORTED
    ? t('settings.voice.unavailable_short')
    : voiceOn
      ? t('settings.on')
      : t('settings.off');
  voiceUnavailable.hidden = SPEECH_SUPPORTED;
  renderCloseProtection();
  autostartToggle.checked = state.autostart;
  autostartState.textContent = state.autostart ? t('settings.on') : t('settings.off');
  langInput.disabled = !SPEECH_SUPPORTED;
  langToggle.disabled = !SPEECH_SUPPORTED;
  langUnavailable.hidden = SPEECH_SUPPORTED;
  if (!SPEECH_SUPPORTED) closeLangDropdown();
  if (!langOpen) langToggle.setAttribute('aria-label', t('settings.voice_language.open_list'));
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
  langToggle.setAttribute('aria-label', t('settings.voice_language.close_list'));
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
  langToggle.setAttribute('aria-label', t('settings.voice_language.open_list'));
  langDropdown.hidden = true;
  setActiveVoiceLanguage(null);
  renderVoiceLanguages();
}

function voiceLanguageLabel(code, fallback) {
  if (!code) return t('settings.voice_language.system');
  try {
    const names = new Intl.DisplayNames([I18n.code], { type: 'language' });
    const label = names.of(code);
    if (label && label.toLowerCase() !== code.toLowerCase()) {
      return label.charAt(0).toUpperCase() + label.slice(1);
    }
  } catch {}
  return fallback;
}

function updateVoiceLanguage(lang) {
  const name = voiceLanguageLabel(lang.code, lang.fallback);
  lang.name = name;
  lang.search = `${name} ${lang.fallback || ''} ${lang.code} ${lang.extra || ''}`.toLowerCase();
  lang.el.dataset.search = lang.search;
  const nameEl = lang.el.querySelector('.lang-name');
  if (nameEl) nameEl.textContent = name;
}

function updateVoiceLanguageLabels() {
  voiceLanguageOptions.forEach(updateVoiceLanguage);
}

function addVoiceLanguage(code, fallback, extra) {
  const option = document.createElement('div');
  option.className = 'lang-option';
  option.id = `voice-lang-opt-${voiceLanguageOptions.length}`;
  option.setAttribute('role', 'option');
  option.setAttribute('aria-selected', 'false');
  option.dataset.code = code;
  const text = document.createElement('span');
  text.className = 'lang-name';
  option.append(text);
  if (code) {
    const codeText = document.createElement('span');
    codeText.className = 'lang-code';
    codeText.textContent = code;
    option.append(codeText);
  }
  langList.append(option);
  const lang = { code, fallback, extra, name: fallback, search: '', el: option };
  voiceLanguageOptions.push(lang);
  updateVoiceLanguage(lang);
}

function findVoiceLanguage(value) {
  const raw = value.trim().toLowerCase();
  if (!raw) return null;
  return (
    voiceLanguageOptions.find(
      (lang) =>
        lang.name.toLowerCase() === raw ||
        (lang.fallback && lang.fallback.toLowerCase() === raw) ||
        (lang.code && lang.code.toLowerCase() === raw),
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
    showLangError(t('settings.voice_language.error_empty'));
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
  showLangError(t('settings.voice_language.error_not_found'));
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
        showLangError(t('settings.voice_language.error_not_found'));
      } else {
        showLangError(t('settings.voice_language.error_empty'));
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

function showUiLangError(message) {
  uiLangError.hidden = !message;
  uiLangError.textContent = message || '';
}

function showUiLangStatus(message) {
  uiLangStatus.hidden = !message;
  uiLangStatus.textContent = message || '';
}

function clearUiLangMessages() {
  showUiLangError('');
  showUiLangStatus('');
}

const MORE_ICON =
  '<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><circle cx="5" cy="12" r="1.7"/><circle cx="12" cy="12" r="1.7"/><circle cx="19" cy="12" r="1.7"/></svg>';
const WARNING_ICON =
  '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3.5 2.8 19.5h18.4Z"/><path d="M12 9.5v4.5M12 16.8h.01"/></svg>';

function sameId(a, b) {
  return String(a || '').toLowerCase() === String(b || '').toLowerCase();
}

function askConfirm({ title, text, acceptLabel }) {
  return new Promise((resolve) => {
    if (confirmResolver) confirmResolver(false);
    confirmResolver = resolve;
    confirmTitle.textContent = title;
    confirmText.textContent = text;
    confirmAccept.textContent = acceptLabel;
    confirmModal.hidden = false;
    confirmAccept.focus();
  });
}

function finishConfirm(result) {
  confirmModal.hidden = true;
  const resolve = confirmResolver;
  confirmResolver = null;
  if (resolve) resolve(result);
}

function closeLangMenu() {
  langMenu.hidden = true;
  langMenu.innerHTML = '';
  langMenuEntryId = null;
}

function openLangMenu(entry, anchor) {
  if (langMenuEntryId && sameId(langMenuEntryId, entry.id)) {
    closeLangMenu();
    return;
  }
  closeLangMenu();
  closeThemeMenu();
  const items = [];
  if (!entry.builtin) {
    items.push({
      label: t('settings.ui_language.edit'),
      action: () => editLanguage(entry),
    });
  }
  items.push({
    label: t('settings.ui_language.fork'),
    action: () => forkLanguage(entry),
  });
  if (!entry.builtin) {
    items.push({
      label: t('common.delete'),
      action: () => deleteLanguageFlow(entry),
      danger: true,
    });
  }
  items.forEach((item) => {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = `lang-menu-item${item.danger ? ' danger' : ''}`;
    btn.setAttribute('role', 'menuitem');
    btn.textContent = item.label;
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      closeLangMenu();
      item.action();
    });
    langMenu.append(btn);
  });
  langMenu.hidden = false;
  const rect = anchor.getBoundingClientRect();
  const menuRect = langMenu.getBoundingClientRect();
  let left = rect.right - menuRect.width;
  if (left < 8) left = 8;
  let top = rect.bottom + 4;
  if (top + menuRect.height > window.innerHeight - 8) {
    top = rect.top - menuRect.height - 4;
  }
  if (top < 8) top = 8;
  langMenu.style.left = `${left}px`;
  langMenu.style.top = `${top}px`;
  langMenuEntryId = entry.id;
}

async function editLanguage(entry) {
  clearUiLangMessages();
  try {
    await invoke('edit_language', { id: entry.id });
  } catch (err) {
    showUiLangError(String(err));
  }
}

async function forkLanguage(entry) {
  clearUiLangMessages();
  try {
    const info = await invoke('fork_language', { id: entry.id });
    showUiLangStatus(t('settings.ui_language.forked', { name: info.name }));
    await refreshLanguagesAndSettings();
  } catch (err) {
    showUiLangError(String(err));
  }
}

async function deleteLanguageFlow(entry) {
  clearUiLangMessages();
  const ok = await askConfirm({
    title: t('settings.ui_language.delete_title'),
    text: t('settings.ui_language.delete_text', { name: entry.name, code: entry.code }),
    acceptLabel: t('common.delete'),
  });
  if (!ok) return;
  try {
    await invoke('delete_language', { id: entry.id });
    expandedMissing.delete(entry.id);
    await refreshLanguagesAndSettings();
  } catch (err) {
    showUiLangError(String(err));
  }
}

async function createTemplateFlow() {
  clearUiLangMessages();
  try {
    const info = await invoke('create_language_template');
    showUiLangStatus(t('settings.ui_language.template_created', { id: info.id }));
    await refreshLanguagesAndSettings();
  } catch (err) {
    showUiLangError(String(err));
  }
}

function addUiLanguageOption(entry, options = {}) {
  const item = document.createElement('div');
  item.className = 'ui-lang-item';
  const row = document.createElement('div');
  row.className = 'ui-lang-row';
  const choice = document.createElement('button');
  choice.type = 'button';
  choice.className = 'ui-lang-choice';
  choice.setAttribute('role', 'radio');
  const selected = options.system ? state.uiLanguage === '' : sameId(state.uiLanguage, entry.id);
  choice.setAttribute('aria-checked', String(selected));
  choice.classList.toggle('selected', selected);
  choice.dataset.id = options.system ? '' : entry.id;
  const radio = document.createElement('span');
  radio.className = 'ui-lang-radio';
  radio.setAttribute('aria-hidden', 'true');
  const nameEl = document.createElement('span');
  nameEl.className = 'ui-lang-name';
  nameEl.textContent = options.system ? t('settings.ui_language.system') : entry.name;
  choice.append(radio, nameEl);
  const codeEl = document.createElement('span');
  codeEl.className = 'ui-lang-code';
  codeEl.textContent = options.system ? I18n.code : entry.code;
  choice.append(codeEl);
  if (!options.system && entry.builtin) {
    const badge = document.createElement('span');
    badge.className = 'ui-lang-badge';
    badge.textContent = t('settings.ui_language.builtin');
    choice.append(badge);
  }
  choice.addEventListener('click', () => selectUiLanguage(options.system ? '' : entry.id));
  row.append(choice);

  if (!options.system && entry.missing?.length) {
    const warning = document.createElement('button');
    warning.type = 'button';
    warning.className = 'ui-lang-warning';
    const summary = t('settings.ui_language.incomplete_short', { count: entry.missing.length });
    warning.title = summary;
    warning.setAttribute('aria-label', summary);
    const expanded = expandedMissing.has(entry.id);
    warning.setAttribute('aria-expanded', String(expanded));
    warning.innerHTML = WARNING_ICON;
    warning.addEventListener('click', (e) => {
      e.stopPropagation();
      if (expandedMissing.has(entry.id)) expandedMissing.delete(entry.id);
      else expandedMissing.add(entry.id);
      renderUiLanguages();
    });
    row.append(warning);
  }

  if (!options.system) {
    const actions = document.createElement('button');
    actions.type = 'button';
    actions.className = 'ui-lang-action';
    actions.title = t('settings.ui_language.menu_aria');
    actions.setAttribute('aria-label', `${t('settings.ui_language.menu_aria')}: ${entry.name}`);
    actions.setAttribute('aria-haspopup', 'menu');
    actions.innerHTML = MORE_ICON;
    actions.addEventListener('click', (e) => {
      e.stopPropagation();
      openLangMenu(entry, actions);
    });
    row.append(actions);
  }
  item.append(row);

  if (!options.system && entry.missing?.length && expandedMissing.has(entry.id)) {
    const details = document.createElement('div');
    details.className = 'ui-lang-missing';
    const heading = document.createElement('div');
    heading.className = 'ui-lang-missing-title';
    heading.textContent = t('settings.ui_language.incomplete_short', { count: entry.missing.length });
    const label = document.createElement('div');
    label.className = 'ui-lang-missing-label';
    label.textContent = t('settings.ui_language.incomplete_details');
    const list = document.createElement('div');
    list.className = 'ui-lang-missing-list';
    entry.missing.forEach((key) => {
      const code = document.createElement('code');
      code.textContent = key;
      list.append(code);
    });
    details.append(heading, label, list);
    item.append(details);
  }
  uiLangList.append(item);
}

function renderUiLanguages() {
  uiLangList.innerHTML = '';
  addUiLanguageOption(null, { system: true });
  languages.forEach((lang) => addUiLanguageOption(lang));
}

async function reloadLanguage() {
  closeLangMenu();
  try {
    await I18n.load();
  } catch (err) {
    console.error('Не удалось загрузить язык интерфейса:', err);
  }
  I18n.apply();
  updateVoiceLanguageLabels();
  if (!SPEECH_SUPPORTED) closeLangDropdown();
  if (document.activeElement !== langInput) syncVoiceLanguageInput();
  renderControls();
  render();
  renderUiLanguages();
  renderThemes();
}

async function refreshLanguagesAndSettings() {
  try {
    const [list, settings] = await Promise.all([
      invoke('list_languages'),
      invoke('get_settings'),
    ]);
    languages = Array.isArray(list) ? list : [];
    state.uiLanguage = settings.ui_language || '';
  } catch (err) {
    console.error('Не удалось загрузить список языков:', err);
  }
  await reloadLanguage();
}

async function selectUiLanguage(id) {
  const target = id
    ? languages.find((lang) => sameId(lang.id, id))?.id || id
    : '';
  if (sameId(target, state.uiLanguage)) return;
  clearUiLangMessages();
  try {
    await invoke('set_ui_language', { id: target });
    state.uiLanguage = target;
    await reloadLanguage();
  } catch (err) {
    showUiLangError(String(err));
    await refreshLanguagesAndSettings();
  }
}

async function handleDroppedFiles(files) {
  clearUiLangMessages();
  const dropped = [...files];
  if (!dropped.length) return;
  let added = null;
  for (const file of dropped) {
    let content;
    try {
      content = await file.text();
    } catch (err) {
      showUiLangError(String(err));
      return;
    }
    let id = '';
    try {
      id = await invoke('language_file_id', { filename: file.name });
    } catch {}
    const existing = languages.find((lang) => !lang.builtin && sameId(lang.id, id));
    let overwrite = false;
    if (existing) {
      const ok = await askConfirm({
        title: t('settings.ui_language.replace_title'),
        text: t('settings.ui_language.replace_text', {
          id: existing.id,
          name: existing.name,
        }),
        acceptLabel: t('common.replace'),
      });
      if (!ok) continue;
      overwrite = true;
    }
    try {
      added = await invoke('add_language', {
        content,
        filename: file.name,
        overwrite,
      });
    } catch (err) {
      showUiLangError(String(err));
      return;
    }
  }
  if (added) showUiLangStatus(t('settings.ui_language.added', { name: added.name }));
  await refreshLanguagesAndSettings();
}

function setupUiLanguageControls() {
  confirmCancel.addEventListener('click', () => finishConfirm(false));
  confirmAccept.addEventListener('click', () => finishConfirm(true));
  confirmModal.addEventListener('click', (e) => {
    if (e.target === confirmModal) finishConfirm(false);
  });
  openLangFolder.addEventListener('click', () => {
    invoke('open_languages_folder').catch((err) => showUiLangError(String(err)));
  });
  createLangTemplate.addEventListener('click', createTemplateFlow);
  document.addEventListener('mousedown', (e) => {
    if (langMenu.hidden) return;
    if (langMenu.contains(e.target) || e.target.closest('.ui-lang-action')) return;
    closeLangMenu();
  });
  window.addEventListener('scroll', closeLangMenu, true);
  window.addEventListener('resize', closeLangMenu);
  setupDropZone(uiLangDrop, handleDroppedFiles);
  window.addEventListener('dragover', (e) => e.preventDefault());
  window.addEventListener('drop', (e) => e.preventDefault());
}

function setupDropZone(el, handler) {
  ['dragenter', 'dragover'].forEach((type) => {
    el.addEventListener(type, (e) => {
      e.preventDefault();
      e.stopPropagation();
      el.classList.add('dragover');
    });
  });
  el.addEventListener('dragleave', (e) => {
    if (!el.contains(e.relatedTarget)) el.classList.remove('dragover');
  });
  el.addEventListener('drop', (e) => {
    e.preventDefault();
    e.stopPropagation();
    el.classList.remove('dragover');
    handler(e.dataTransfer?.files || []);
  });
}

function showThemeError(message) {
  themeError.hidden = !message;
  themeError.textContent = message || '';
}

function showThemeStatus(message) {
  themeStatus.hidden = !message;
  themeStatus.textContent = message || '';
}

function clearThemeMessages() {
  showThemeError('');
  showThemeStatus('');
}

function closeThemeMenu() {
  themeMenu.hidden = true;
  themeMenu.innerHTML = '';
  themeMenuEntryId = null;
}

function openThemeMenu(entry, anchor) {
  if (themeMenuEntryId && sameId(themeMenuEntryId, entry.id)) {
    closeThemeMenu();
    return;
  }
  closeThemeMenu();
  closeLangMenu();
  const items = [];
  if (!entry.builtin) {
    items.push({
      label: t('settings.theme.edit'),
      action: () => editTheme(entry),
    });
  }
  items.push({
    label: t('settings.theme.fork'),
    action: () => forkTheme(entry),
  });
  if (!entry.builtin) {
    items.push({
      label: t('common.delete'),
      action: () => deleteThemeFlow(entry),
      danger: true,
    });
  }
  items.forEach((item) => {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = `lang-menu-item${item.danger ? ' danger' : ''}`;
    btn.setAttribute('role', 'menuitem');
    btn.textContent = item.label;
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      closeThemeMenu();
      item.action();
    });
    themeMenu.append(btn);
  });
  themeMenu.hidden = false;
  const rect = anchor.getBoundingClientRect();
  const menuRect = themeMenu.getBoundingClientRect();
  let left = rect.right - menuRect.width;
  if (left < 8) left = 8;
  let top = rect.bottom + 4;
  if (top + menuRect.height > window.innerHeight - 8) {
    top = rect.top - menuRect.height - 4;
  }
  if (top < 8) top = 8;
  themeMenu.style.left = `${left}px`;
  themeMenu.style.top = `${top}px`;
  themeMenuEntryId = entry.id;
}

async function editTheme(entry) {
  clearThemeMessages();
  try {
    await invoke('edit_theme', { id: entry.id });
  } catch (err) {
    showThemeError(String(err));
  }
}

async function forkTheme(entry) {
  clearThemeMessages();
  try {
    const info = await invoke('fork_theme', { id: entry.id });
    showThemeStatus(t('settings.theme.forked', { name: info.name }));
    await refreshThemesAndSettings();
  } catch (err) {
    showThemeError(String(err));
  }
}

async function deleteThemeFlow(entry) {
  clearThemeMessages();
  const ok = await askConfirm({
    title: t('settings.theme.delete_title'),
    text: t('settings.theme.delete_text', { name: entry.name, id: entry.id }),
    acceptLabel: t('common.delete'),
  });
  if (!ok) return;
  try {
    await invoke('delete_theme', { id: entry.id });
    expandedThemeWarnings.delete(entry.id);
    await refreshThemesAndSettings();
  } catch (err) {
    showThemeError(String(err));
  }
}

async function createThemeTemplateFlow() {
  clearThemeMessages();
  try {
    const info = await invoke('create_theme_template');
    showThemeStatus(t('settings.theme.template_created', { id: info.id }));
    await refreshThemesAndSettings();
  } catch (err) {
    showThemeError(String(err));
  }
}

function themeWarningText(warning) {
  const key =
    warning.kind === 'invisible'
      ? 'settings.theme.warning_invisible'
      : 'settings.theme.warning_low_contrast';
  return t(key, {
    text: t(`settings.theme.${warning.text_token}`),
    background: t(`settings.theme.${warning.background}`),
  });
}

function themeWarningLines(entry) {
  const lines = (entry.warnings || []).map(themeWarningText);
  if (entry.missing?.length) {
    lines.push(t('settings.theme.incomplete_short', { count: entry.missing.length }));
  }
  return lines;
}

function addThemeOption(entry) {
  const item = document.createElement('div');
  item.className = 'ui-lang-item';
  const row = document.createElement('div');
  row.className = 'ui-lang-row';
  const choice = document.createElement('button');
  choice.type = 'button';
  choice.className = 'ui-lang-choice';
  choice.setAttribute('role', 'radio');
  const selected = sameId(state.theme, entry.id);
  choice.setAttribute('aria-checked', String(selected));
  choice.classList.toggle('selected', selected);
  choice.dataset.id = entry.id;
  const radio = document.createElement('span');
  radio.className = 'ui-lang-radio';
  radio.setAttribute('aria-hidden', 'true');
  const nameEl = document.createElement('span');
  nameEl.className = 'ui-lang-name';
  nameEl.textContent = entry.name;
  choice.append(radio, nameEl);
  if (!entry.builtin) {
    const idEl = document.createElement('span');
    idEl.className = 'ui-lang-code';
    idEl.textContent = entry.id;
    choice.append(idEl);
  } else {
    const badge = document.createElement('span');
    badge.className = 'ui-lang-badge';
    badge.textContent = t('settings.theme.builtin');
    choice.append(badge);
  }
  choice.addEventListener('click', () => selectTheme(entry.id));
  row.append(choice);

  const warnings = entry.warnings || [];
  const missing = entry.missing || [];
  if (warnings.length || missing.length) {
    const warning = document.createElement('button');
    warning.type = 'button';
    warning.className = 'ui-lang-warning';
    const lines = themeWarningLines(entry);
    const summary = [];
    if (warnings.length) {
      summary.push(t('settings.theme.warnings_summary', { count: warnings.length }));
    }
    if (missing.length) {
      summary.push(t('settings.theme.incomplete_short', { count: missing.length }));
    }
    warning.title = lines.join('\n');
    warning.setAttribute('aria-label', summary.join('; '));
    const expanded = expandedThemeWarnings.has(entry.id);
    warning.setAttribute('aria-expanded', String(expanded));
    warning.innerHTML = WARNING_ICON;
    warning.addEventListener('click', (e) => {
      e.stopPropagation();
      if (expandedThemeWarnings.has(entry.id)) expandedThemeWarnings.delete(entry.id);
      else expandedThemeWarnings.add(entry.id);
      renderThemes();
    });
    row.append(warning);
  }

  const actions = document.createElement('button');
  actions.type = 'button';
  actions.className = 'ui-lang-action';
  actions.title = t('settings.theme.menu_aria');
  actions.setAttribute('aria-label', `${t('settings.theme.menu_aria')}: ${entry.name}`);
  actions.setAttribute('aria-haspopup', 'menu');
  actions.innerHTML = MORE_ICON;
  actions.addEventListener('click', (e) => {
    e.stopPropagation();
    openThemeMenu(entry, actions);
  });
  row.append(actions);
  item.append(row);

  if ((warnings.length || missing.length) && expandedThemeWarnings.has(entry.id)) {
    const details = document.createElement('div');
    details.className = 'ui-lang-missing';
    const heading = document.createElement('div');
    heading.className = 'ui-lang-missing-title';
    heading.textContent = [
      warnings.length ? t('settings.theme.warnings_summary', { count: warnings.length }) : '',
      missing.length ? t('settings.theme.incomplete_short', { count: missing.length }) : '',
    ]
      .filter(Boolean)
      .join(' · ');
    details.append(heading);
    if (warnings.length) {
      const label = document.createElement('div');
      label.className = 'ui-lang-missing-label';
      label.textContent = t('settings.theme.warning_details');
      const list = document.createElement('div');
      list.className = 'ui-theme-warning-list';
      warnings.forEach((warning) => {
        const line = document.createElement('div');
        line.className = 'ui-theme-warning-line';
        line.textContent = themeWarningText(warning);
        list.append(line);
      });
      details.append(label, list);
    }
    if (missing.length) {
      const label = document.createElement('div');
      label.className = 'ui-lang-missing-label';
      label.textContent = t('settings.ui_language.incomplete_details');
      const list = document.createElement('div');
      list.className = 'ui-lang-missing-list';
      missing.forEach((key) => {
        const code = document.createElement('code');
        code.textContent = key;
        list.append(code);
      });
      details.append(label, list);
    }
    item.append(details);
  }
  themeList.append(item);
}

function renderThemes() {
  themeList.innerHTML = '';
  themes.forEach((entry) => addThemeOption(entry));
}

async function selectTheme(id) {
  const target = themes.find((theme) => sameId(theme.id, id))?.id || id;
  if (sameId(target, state.theme)) return;
  clearThemeMessages();
  try {
    await invoke('set_theme', { id: target });
    state.theme = target;
    await Theme.load();
    renderThemes();
  } catch (err) {
    showThemeError(String(err));
    await refreshThemesAndSettings();
  }
}

async function refreshThemesAndSettings() {
  try {
    const [list, settings] = await Promise.all([
      invoke('list_themes'),
      invoke('get_settings'),
    ]);
    themes = Array.isArray(list) ? list : [];
    state.theme = settings.theme || 'builtin:dark';
  } catch (err) {
    console.error('Не удалось загрузить список тем:', err);
  }
  try {
    await Theme.load();
  } catch (err) {
    console.error('Не удалось загрузить тему интерфейса:', err);
  }
  renderThemes();
}

async function handleDroppedThemeFiles(files) {
  clearThemeMessages();
  const dropped = [...files];
  if (!dropped.length) return;
  let added = null;
  for (const file of dropped) {
    let content;
    try {
      content = await file.text();
    } catch (err) {
      showThemeError(String(err));
      return;
    }
    let id = '';
    try {
      id = await invoke('theme_file_id', { filename: file.name });
    } catch {}
    const existing = themes.find((theme) => !theme.builtin && sameId(theme.id, id));
    let overwrite = false;
    if (existing) {
      const ok = await askConfirm({
        title: t('settings.theme.replace_title'),
        text: t('settings.theme.replace_text', {
          id: existing.id,
          name: existing.name,
        }),
        acceptLabel: t('common.replace'),
      });
      if (!ok) continue;
      overwrite = true;
    }
    try {
      added = await invoke('add_theme', {
        content,
        filename: file.name,
        overwrite,
      });
    } catch (err) {
      showThemeError(String(err));
      return;
    }
  }
  if (added) showThemeStatus(t('settings.theme.added', { name: added.name }));
  await refreshThemesAndSettings();
}

function setupThemeControls() {
  openThemeFolder.addEventListener('click', () => {
    invoke('open_themes_folder').catch((err) => showThemeError(String(err)));
  });
  createThemeTemplate.addEventListener('click', createThemeTemplateFlow);
  document.addEventListener('mousedown', (e) => {
    if (themeMenu.hidden) return;
    if (themeMenu.contains(e.target) || themeList.contains(e.target.closest('.ui-lang-action'))) return;
    closeThemeMenu();
  });
  window.addEventListener('scroll', closeThemeMenu, true);
  window.addEventListener('resize', closeThemeMenu);
  setupDropZone(themeDrop, handleDroppedThemeFiles);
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
  const name = t(info.nameKey);
  cpLevel.textContent = t('settings.close_protection.level', { level });
  cpName.textContent = name;
  cpDesc.textContent = t(info.descKey);
  cpTrack.setAttribute('aria-valuenow', String(level));
  cpTrack.setAttribute('aria-valuetext', t('settings.close_protection.valuetext', { level, name }));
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
  hotkeyValue.textContent = t('settings.hotkey.recording');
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
    showHotkeyError(t('settings.hotkey.error'));
    return;
  }
  const combo = [...mods, key].join('+');
  recording = false;
  hotkeyValue.textContent = t('settings.hotkey.saving');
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
  if (!confirmModal.hidden) {
    if (e.key === 'Escape') {
      e.preventDefault();
      finishConfirm(false);
    }
    return;
  }
  if (!langMenu.hidden) {
    if (e.key === 'Escape') {
      e.preventDefault();
      closeLangMenu();
    }
    return;
  }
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
    const [settings, list, themeInfos] = await Promise.all([
      invoke('get_settings'),
      invoke('list_languages'),
      invoke('list_themes'),
    ]);
    state = {
      hotkey: settings.hotkey,
      screen: settings.screen,
      monitor: settings.monitor,
      position: settings.position,
      calculator: settings.calculator !== false,
      voiceInput: settings.voice_input !== false,
      voiceLanguage: settings.voice_language || '',
      closeProtection: Number(settings.close_protection) || 3,
      uiLanguage: settings.ui_language || '',
      theme: settings.theme || 'builtin:dark',
      autostart: settings.autostart === true,
    };
    languages = Array.isArray(list) ? list : [];
    themes = Array.isArray(themeInfos) ? themeInfos : [];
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
  try {
    await Theme.load();
  } catch (err) {
    console.error('Не удалось загрузить тему интерфейса:', err);
  }
  await reloadLanguage();
}

buildVoiceLanguages();
setupUiLanguageControls();
setupThemeControls();
load();
