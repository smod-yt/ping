const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;
const { listen } = window.__TAURI__.event;

const t = I18n.t;
const { parseHeadersText } = window.PingPure;

const CATEGORIES = {
  providers: {
    titleKey: 'cat.providers.title',
    descKey: 'cat.providers.desc',
    keywords: [
      'провайдер', 'провайдеры', 'модель', 'модели', 'api', 'ключ', 'токен', 'base_url', 'url', 'протокол',
      'openai', 'anthropic', 'google', 'gemini', 'deepseek', 'openrouter', 'groq', 'together', 'fireworks',
      'hugging face', 'cerebras', 'perplexity', 'xai', 'grok', 'mistral', 'cohere', 'ollama', 'lm studio', 'vllm',
      'кастомный', 'свой провайдер', 'изображения', 'фото', 'видео', 'аудио', 'файлы', 'размышления', 'стриминг',
      'поиск в интернете', 'веб-поиск', 'контекст', 'лимит', 'автоопределение', 'каталог', 'видимость', 'алиас',
      'системный', 'промпт', 'промт', 'инструкция', 'сообщение', 'роль',
      'providers', 'models', 'api key', 'protocol', 'custom', 'images', 'photo', 'video', 'audio', 'files',
      'reasoning', 'streaming', 'web search', 'context', 'auto-detect', 'catalog', 'alias', 'visible',
      'system prompt', 'prompt', 'instruction', 'message', 'role',
    ],
  },
  input: {
    titleKey: 'cat.input.title',
    descKey: 'cat.input.desc',
    keywords: [
      'ввод', 'горячая', 'клавиша', 'клавиши', 'сочетание', 'hotkey', 'ctrl', 'space', 'shift',
      'калькулятор', 'вычисление', 'арифметика', 'математика', 'голос', 'голосовой', 'микрофон', 'диктовка', 'речь',
      'язык', 'распознавание', 'перевод', 'input', 'calculator', 'voice', 'microphone', 'speech',
      'language', 'locale', 'keyboard', 'shortcut',
    ],
  },
  window: {
    titleKey: 'cat.window.title',
    descKey: 'cat.window.desc',
    keywords: [
      'экран', 'монитор', 'дисплей', 'основной', 'активный', 'курсор', 'вручную', 'вызов',
      'положение', 'позиция', 'центр', 'выше', 'ниже', 'верхний', 'нижний', 'левый', 'правый', 'угол',
      'закрытие', 'закрыть', 'случайное', 'защита', 'подтверждение',
      'запуск', 'автозапуск', 'автозагрузка', 'старт', 'система', 'windows', 'трей',
      'screen', 'monitor', 'display', 'position', 'close', 'protection', 'startup', 'autostart', 'boot', 'launch',
    ],
  },
  appearance: {
    titleKey: 'cat.appearance.title',
    descKey: 'cat.appearance.desc',
    keywords: [
      'кастомизация', 'цвет', 'цвета', 'фон', 'размер', 'размеры', 'ширина', 'высота', 'отступ', 'отступы',
      'шрифт', 'шрифты', 'код', 'контраст', 'читаемость', 'тема', 'темы', 'оформление', 'dpi',
      'локализация', 'язык', 'язык интерфейса', 'перевод', 'файл', 'json', 'папка', 'удалить', 'drag', 'drop',
      'appearance', 'color', 'background', 'size', 'width', 'height', 'spacing', 'font', 'code', 'contrast',
      'theme', 'themes', 'window', 'language', 'interface language', 'locale', 'localization', 'file', 'folder',
      'delete', 'translation', 'анимация', 'анимации', 'эффекты', 'свечение', 'блики', 'переходы', 'glass',
      'animation', 'animations', 'motion', 'effects', 'glow', 'transition', 'liquid glass',
    ],
  },
  context: {
    titleKey: 'cat.context.title',
    descKey: 'cat.context.desc',
    keywords: [
      'автоматический', 'контекст', 'ак', 'скриншот', 'экран', 'выделенный', 'текст',
      'активное', 'окно', 'приложение', 'процесс', 'белый', 'чёрный', 'черный', 'список',
      'уровень', 'строгость', 'выкл', 'простой', 'строгий',
      'automatic', 'context', 'screenshot', 'screen', 'selected', 'text', 'active', 'window',
      'application', 'process', 'whitelist', 'blacklist', 'level', 'strict', 'simple',
    ],
  },
  other: {
    titleKey: 'cat.other.title',
    descKey: 'cat.other.desc',
    keywords: [
      'прочее', 'другое', 'разное', 'мастер', 'настройка', 'первичная', 'заново', 'дополнительно',
      'other', 'misc', 'more', 'wizard', 'setup', 'onboarding', 'restart',
    ],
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
  voice_hotkey: [
    'голос', 'голосовой', 'диктовка', 'микрофон', 'горячая', 'клавиша', 'сочетание', 'вызов',
    'voice', 'hotkey', 'dictation', 'shortcut', 'ctrl', 'shift', 'space',
  ],
  screenshot_hotkeys: [
    'скриншот', 'горячая', 'клавиша', 'ctrl', 's', 'shift', 'экран', 'область', 'фокус',
    'screenshot', 'hotkey', 'screen', 'region', 'area', 'focus',
  ],
  screenshot_action: [
    'скриншот', 'действие', 'добавлять', 'заменять', 'удалять', 'переключение', 'горячая',
    'screenshot', 'action', 'add', 'replace', 'remove', 'toggle',
  ],
  auto_context_level: [
    'автоматический', 'контекст', 'уровень', 'строгость', 'выкл', 'простой', 'строгий',
    'список', 'белый', 'чёрный', 'черный', 'приложение', 'скриншот', 'выделенный', 'окно',
    'automatic', 'context', 'level', 'strict', 'simple', 'off', 'whitelist', 'blacklist',
  ],
  auto_context_lists: [
    'автоматический', 'контекст', 'белый', 'чёрный', 'черный', 'список', 'приложение', 'процесс',
    'окно', 'путь', 'executable', 'чёрный список', 'белый список', 'поиск', 'обзор',
    'automatic', 'context', 'whitelist', 'blacklist', 'application', 'process', 'window',
    'path', 'executable', 'search', 'browse',
  ],
  auto_context_types: [
    'автоматический', 'контекст', 'что добавлять', 'скриншот', 'выделенный', 'текст', 'активное', 'окно',
    'automatic', 'context', 'screenshot', 'selection', 'selected text', 'active window',
  ],
  auto_context_screen: [
    'автоматический', 'контекст', 'скриншот', 'экран', 'монитор', 'дисплей', 'основной', 'активный',
    'курсор', 'выбранный', 'вызов',
    'automatic', 'context', 'screenshot', 'screen', 'monitor', 'display', 'primary', 'active', 'cursor',
  ],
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
  theme_editor: [
    'тема', 'темы', 'цвет', 'цвета', 'фон', 'шрифт', 'шрифты', 'размер', 'размеры', 'ширина', 'высота',
    'отступ', 'отступы', 'окно', 'код', 'контраст', 'читаемость', 'сохранить', 'отклонить', 'изменения',
    'theme', 'themes', 'color', 'background', 'font', 'size', 'width', 'height', 'spacing', 'window',
    'code', 'contrast', 'save', 'discard', 'changes',
  ],
  animations: [
    'анимация', 'анимации', 'уровень', 'выкл', 'минимальные', 'минимум', 'баланс', 'максимум',
    'геометрия', 'окно', 'текст', 'ответ', 'прокрутка', 'свитчи', 'кнопки', 'hover', 'active',
    'эффекты', 'liquid glass', 'свечение', 'блики', 'glow', 'тени', 'переходы',
    'animation', 'animations', 'level', 'off', 'minimal', 'balanced', 'max', 'maximum',
    'geometry', 'window', 'stream', 'answer', 'scroll', 'controls', 'buttons', 'effects', 'glow',
  ],
  providers_active: [
    'провайдер', 'модель', 'активный', 'выбор', 'provider', 'model', 'active', 'select',
  ],
  system_prompt: [
    'системный', 'промпт', 'промт', 'инструкция', 'сообщение', 'роль', 'поведение',
    'system', 'prompt', 'instruction', 'message', 'role',
  ],
  providers_connection: [
    'провайдер', 'api', 'ключ', 'base_url', 'url', 'протокол', 'авторизация', 'заголовок', 'bearer', 'x-api-key',
    'проверка', 'подключение', 'соединение', 'тест',
    'provider', 'key', 'protocol', 'authorization', 'header', 'custom', 'test', 'connection',
  ],
  onboarding: [
    'мастер', 'настройка', 'первичная', 'приветствие', 'заново', 'язык', 'тема',
    'wizard', 'setup', 'onboarding', 'first run', 'restart',
  ],
  providers_search: [
    'поиск', 'интернет', 'веб-поиск', 'движок', 'ключ', 'parallel', 'exa', 'web', 'search', 'online', 'engine', 'effective_web_search',
  ],
  providers_autodetect: [
    'автоопределение', 'возможности', 'override', 'переопределение', 'эвристика', 'каталог', 'auto', 'detect', 'capabilities',
  ],
  providers_catalog: [
    'каталог', 'модели', 'список', 'загрузить', 'скрыть', 'показать', 'добавить', 'своя модель', 'видимость', 'алиас',
    'возможности', 'изображения', 'файлы', 'фото', 'видео', 'аудио', 'размышления', 'уровень', 'стриминг', 'контекст', 'лимит',
    'catalog', 'models', 'load', 'hide', 'show', 'add', 'custom', 'visible', 'alias', 'capabilities', 'images', 'files',
    'photo', 'video', 'audio', 'reasoning', 'level', 'streaming', 'context', 'limit',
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

const AUTO_CONTEXT_LEVELS = {
  0: { nameKey: 'settings.auto_context.level_1.name', descKey: 'settings.auto_context.level_1.desc' },
  1: { nameKey: 'settings.auto_context.level_2.name', descKey: 'settings.auto_context.level_2.desc' },
  2: { nameKey: 'settings.auto_context.level_3.name', descKey: 'settings.auto_context.level_3.desc' },
};

const ANIMATION_LEVELS = {
  1: { nameKey: 'settings.animations.level_1.name', descKey: 'settings.animations.level_1.desc' },
  2: { nameKey: 'settings.animations.level_2.name', descKey: 'settings.animations.level_2.desc' },
  3: { nameKey: 'settings.animations.level_3.name', descKey: 'settings.animations.level_3.desc' },
  4: { nameKey: 'settings.animations.level_4.name', descKey: 'settings.animations.level_4.desc' },
};

const THEME_COLOR_KEYS = [
  'bg_canvas', 'bg_surface', 'bg_surface_elevated', 'bg_code',
  'accent_solid', 'accent_end', 'accent_contrast', 'border_subtle',
  'cap_images', 'cap_files', 'cap_video', 'cap_audio', 'cap_reasoning', 'cap_web_search',
  'text_primary', 'text_secondary', 'text_muted',
];
const THEME_WINDOW_FIELDS = [
  { key: 'collapsed_width', min: 200, max: 3000, step: 1 },
  { key: 'collapsed_min_width', min: 200, max: 3000, step: 1 },
  { key: 'collapsed_max_width', min: 200, max: 3000, step: 1 },
  { key: 'expanded_width', min: 200, max: 3000, step: 1 },
  { key: 'expanded_min_width', min: 200, max: 3000, step: 1 },
  { key: 'expanded_max_width', min: 200, max: 3000, step: 1 },
  { key: 'min_height', min: 48, max: 400, step: 1 },
  { key: 'max_height_ratio', min: 0.3, max: 1, step: 0.01 },
];
const THEME_SPACING_FIELDS = [
  { key: 'content_padding_x', min: 0, max: 64, step: 1 },
  { key: 'content_padding_y', min: 0, max: 64, step: 1 },
  { key: 'content_gap', min: 0, max: 48, step: 1 },
  { key: 'bar_padding_x', min: 0, max: 40, step: 1 },
  { key: 'bar_padding_y', min: 0, max: 32, step: 1 },
];

const buttons = [...document.querySelectorAll('.cat')];
const settingGroups = [...document.querySelectorAll('.setting-group[data-setting]')];

const SETTING_ICONS = {
  screen: '<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>',
  position: '<circle cx="12" cy="12" r="7"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/>',
  close_protection: '<path d="M12 3l7 3v5c0 4.5-2.9 7.8-7 10-4.1-2.2-7-5.5-7-10V6z"/><path d="M9 12l2 2 4-4"/>',
  autostart: '<path d="M12 4v8"/><path d="M7.5 6.5a7 7 0 1 0 9 0"/>',
  hotkey: '<rect x="2" y="6" width="20" height="12" rx="2"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M8 14h8"/>',
  voice_hotkey: '<rect x="9" y="2" width="6" height="12" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3M8 21h8"/>',
  screenshot_hotkeys: '<path d="M3 7V4a1 1 0 0 1 1-1h3M17 3h3a1 1 0 0 1 1 1v3M21 17v3a1 1 0 0 1-1 1h-3M7 21H4a1 1 0 0 1-1-1v-3"/><rect x="8" y="8" width="8" height="8" rx="1.5"/>',
  screenshot_action: '<rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="M21 15l-5-5L5 21"/>',
  calculator: '<rect x="5" y="3" width="14" height="18" rx="2"/><path d="M8 7h8M8 12h.01M12 12h.01M16 12h.01M8 16h.01M12 16h.01M16 16h.01"/>',
  voice: '<rect x="9" y="2" width="6" height="12" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3M8 21h8"/>',
  voice_language: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>',
  auto_context_level: '<path d="M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3"/><circle cx="12" cy="12" r="2.5"/>',
  auto_context_types: '<path d="M9 6h11M9 12h11M9 18h11M4 6l1 1 2-2M4 12l1 1 2-2M4 18l1 1 2-2"/>',
  auto_context_screen: '<rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4M7 10l3 3 6-6"/>',
  auto_context_lists: '<path d="M8 6h13M8 12h13M8 18h13"/><circle cx="4" cy="6" r="1.5"/><circle cx="4" cy="12" r="1.5"/><circle cx="4" cy="18" r="1.5"/>',
  providers_active: '<path d="M7 18h9a4 4 0 0 0 .7-7.94A5.5 5.5 0 0 0 6.1 9.4 3.5 3.5 0 0 0 7 18Z"/>',
  providers_connection: '<path d="M9 2v6M15 2v6M8 8h8v4a4 4 0 0 1-8 0zM12 16v6"/>',
  providers_catalog: '<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v6c0 1.7 3.6 3 8 3s8-1.3 8-3V5M4 11v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6"/>',
  providers_autodetect: '<path d="M4 20l10-10M13 5l1.5 3.5L18 10l-3.5 1.5L13 15l-1.5-3.5L8 10l3.5-1.5z"/>',
  providers_search: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>',
  system_prompt: '<path d="M4 5a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H9l-5 4z"/><path d="M8 8h8M8 12h5"/>',
  onboarding: '<g stroke-width="5.53"><path d="M3.89 11.68A8.34 8.34 0 0 1 12.23 20.02"/><path d="M3.89 3.81A16.21 16.21 0 0 1 20.1 20.02"/></g><circle cx="3.89" cy="20.02" r="2.77" fill="currentColor" stroke="none"/>',
  animations: '<path d="M4 15c2.5-5 5-5 7.5 0s5 5 7.5 0"/><path d="M4 9c2.5-5 5-5 7.5 0s5 5 7.5 0" opacity=".45"/>',
};

function decorateSettingIcons() {
  settingGroups.forEach((group) => {
    const title = group.querySelector('.setting-title');
    const paths = SETTING_ICONS[group.dataset.setting];
    if (!title || !paths || title.querySelector('.setting-icon')) return;
    const icon = document.createElement('span');
    icon.className = `setting-icon${group.dataset.setting === 'onboarding' ? ' signal' : ''}`;
    icon.setAttribute('aria-hidden', 'true');
    icon.innerHTML = `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${paths}</svg>`;
    title.prepend(icon);
  });
}

decorateSettingIcons();
const search = document.getElementById('search');
const settingsLoadError = document.getElementById('settings-load-error');
const settingsLoadErrorText = document.getElementById('settings-load-error-text');
const settingsRetry = document.getElementById('settings-retry');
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
const voiceHotkeyBtn = document.getElementById('voice-hotkey-btn');
const voiceHotkeyValue = document.getElementById('voice-hotkey-value');
const voiceHotkeyError = document.getElementById('voice-hotkey-error');
const systemPromptInput = document.getElementById('system-prompt');
const systemPromptError = document.getElementById('system-prompt-error');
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
const themeEditor = document.getElementById('theme-editor');
const themeEditorReadonly = document.getElementById('theme-editor-readonly');
const themeEditorToolbar = document.getElementById('theme-editor-toolbar');
const themeResetBtn = document.getElementById('theme-reset');
const themeEditorForm = document.getElementById('theme-editor-form');
const themeEditorError = document.getElementById('theme-editor-error');
const themeEditorWarnings = document.getElementById('theme-editor-warnings');
const themeChangeBar = document.getElementById('theme-change-bar');
const themeSaveBtn = document.getElementById('theme-save');
const themeDiscardBtn = document.getElementById('theme-discard');
const confirmModal = document.getElementById('confirm-modal');
const confirmTitle = document.getElementById('confirm-title');
const confirmText = document.getElementById('confirm-text');
const confirmCancel = document.getElementById('confirm-cancel');
const confirmSecondary = document.getElementById('confirm-secondary');
const confirmAccept = document.getElementById('confirm-accept');
const providerSelect = document.getElementById('provider-select');
const activeModelSelect = document.getElementById('active-model-select');
const providersActiveWarning = document.getElementById('providers-active-warning');
const providerConnectionHint = document.getElementById('provider-connection-hint');
const providerForm = document.getElementById('provider-form');
const secretStatusEl = document.getElementById('secret-status');
const searchSecretStatusEl = document.getElementById('search-secret-status');
const providerStatusEl = document.getElementById('provider-status');
const providerErrorEl = document.getElementById('provider-error');
const webSearchToggle = document.getElementById('web-search-toggle');
const webSearchState = document.getElementById('web-search-state');
const webSearchInfo = document.getElementById('web-search-info');
const searchEngineSelect = document.getElementById('search-engine-select');
const searchParallelKey = document.getElementById('search-parallel-key');
const searchExaKey = document.getElementById('search-exa-key');
const searchParallelDelete = document.getElementById('search-parallel-delete');
const searchExaDelete = document.getElementById('search-exa-delete');
const searchEngineWarning = document.getElementById('search-engine-warning');
const autoDetectToggle = document.getElementById('auto-detect-toggle');
const autoDetectState = document.getElementById('auto-detect-state');
const refreshModelsBtn = document.getElementById('refresh-models');
const toggleModelsBtn = document.getElementById('toggle-models');
const addModelToggle = document.getElementById('add-model-toggle');
const addModelForm = document.getElementById('add-model-form');
const addModelId = document.getElementById('add-model-id');
const addModelAlias = document.getElementById('add-model-alias');
const addModelSubmit = document.getElementById('add-model-submit');
const addModelCancel = document.getElementById('add-model-cancel');
const catalogMeta = document.getElementById('catalog-meta');
const modelsPanel = document.getElementById('models-panel');
const modelFilter = document.getElementById('model-filter');
const modelScopeAll = document.getElementById('model-scope-all');
const modelScopeSelector = document.getElementById('model-scope-selector');
const modelListMeta = document.getElementById('model-list-meta');
const modelList = document.getElementById('model-list');
const providerCatalogStatus = document.getElementById('provider-catalog-status');
const providerCatalogError = document.getElementById('provider-catalog-error');
const providerSearchSummary = document.getElementById('provider-search-summary');
const testConnectionBtn = document.getElementById('test-connection');
const testConnectionStatus = document.getElementById('test-connection-status');
const testConnectionError = document.getElementById('test-connection-error');
const openOnboardingBtn = document.getElementById('open-onboarding');
const onboardingError = document.getElementById('onboarding-error');
const systemPromptSummary = document.getElementById('system-prompt-summary');
const providerDisclosures = [...document.querySelectorAll('.provider-disclosure')];
const screenshotHotkeyToggle = document.getElementById('screenshot-hotkey-toggle');
const screenshotRegionHotkeyToggle = document.getElementById('screenshot-region-hotkey-toggle');
const screenshotHotkeyBtn = document.getElementById('screenshot-hotkey-btn');
const screenshotHotkeyValue = document.getElementById('screenshot-hotkey-value');
const screenshotHotkeyError = document.getElementById('screenshot-hotkey-error');
const screenshotRegionHotkeyBtn = document.getElementById('screenshot-region-hotkey-btn');
const screenshotRegionHotkeyValue = document.getElementById('screenshot-region-hotkey-value');
const screenshotRegionHotkeyError = document.getElementById('screenshot-region-hotkey-error');
const voiceHotkeyToggle = document.getElementById('voice-hotkey-toggle');
const screenshotActionButtons = [...document.querySelectorAll('.screenshot-actions .seg-btn')];
const ctxTypeScreenshot = document.getElementById('ctx-type-screenshot');
const ctxTypeSelection = document.getElementById('ctx-type-selection');
const ctxTypeWindow = document.getElementById('ctx-type-window');
const ctxScreenRadios = [...document.querySelectorAll('input[name="ctx-screen"]')];
const ctxMonitorField = document.getElementById('ctx-monitor-field');
const ctxMonitorSelect = document.getElementById('ctx-monitor-select');
const ctxAppsSearch = document.getElementById('ctx-apps-search');
const ctxManualBrowse = document.getElementById('ctx-manual-browse');
const ctxRoot = document.getElementById('context-level');
const ctxTrack = document.getElementById('ctx-track');
const ctxFill = document.getElementById('ctx-fill');
const ctxThumb = document.getElementById('ctx-thumb');
const ctxLevel = document.getElementById('ctx-level');
const ctxName = document.getElementById('ctx-name');
const ctxDesc = document.getElementById('ctx-desc');
const ctxDots = [...ctxTrack.querySelectorAll('.level-dot')];
const ctxLabels = [...document.querySelectorAll('#ctx-labels span')];
const ctxWhiteList = document.getElementById('ctx-white-list');
const ctxBlackList = document.getElementById('ctx-black-list');
const ctxWhiteEmpty = document.getElementById('ctx-white-empty');
const ctxBlackEmpty = document.getElementById('ctx-black-empty');
const ctxListError = document.getElementById('ctx-list-error');
const ctxAddWhite = document.getElementById('ctx-add-white');
const ctxAddBlack = document.getElementById('ctx-add-black');
const contextPicker = document.getElementById('context-picker');
const ctxPickerTitle = document.getElementById('ctx-picker-title');
const ctxPickerSubtitle = document.getElementById('ctx-picker-subtitle');
const ctxPickerError = document.getElementById('ctx-picker-error');
const ctxPickerCancel = document.getElementById('ctx-picker-cancel');
const ctxTabs = [...document.querySelectorAll('.ctx-tab')];
const ctxPanels = [...document.querySelectorAll('.ctx-panel')];
const ctxWindowsStatus = document.getElementById('ctx-windows-status');
const ctxWindowsList = document.getElementById('ctx-windows-list');
const ctxAppsStatus = document.getElementById('ctx-apps-status');
const ctxAppsList = document.getElementById('ctx-apps-list');
const ctxManualPath = document.getElementById('ctx-manual-path');
const ctxManualAdd = document.getElementById('ctx-manual-add');
const contextPreviewChips = [...document.querySelectorAll('#context-preview .context-chip')];
const animRoot = document.getElementById('animation-level');
const animTrack = document.getElementById('anim-track');
const animFill = document.getElementById('anim-fill');
const animThumb = document.getElementById('anim-thumb');
const animLevel = document.getElementById('anim-level');
const animName = document.getElementById('anim-name');
const animDesc = document.getElementById('anim-desc');
const animDots = [...animTrack.querySelectorAll('.level-dot')];
const animLabels = [...document.querySelectorAll('#anim-labels span')];
const animGeometryToggle = document.getElementById('anim-geometry-toggle');
const animStreamToggle = document.getElementById('anim-stream-toggle');
const animControlsToggle = document.getElementById('anim-controls-toggle');
const animEffectsToggle = document.getElementById('anim-effects-toggle');

let activeId = 'providers';
let state = {
  hotkey: 'Ctrl+Space',
  voiceHotkey: 'Ctrl+Shift+Space',
  systemPrompt: '',
  screen: 'primary',
  monitor: '',
  position: 'center-below',
  calculator: true,
  voiceInput: true,
  voiceLanguage: '',
  closeProtection: 3,
  autoContextLevel: 0,
  autoContextWhitelist: [],
  autoContextBlacklist: [],
  autoContextScreenshot: true,
  autoContextSelection: true,
  autoContextWindow: true,
  autoContextScreen: 'primary',
  autoContextMonitor: '',
  screenshotHotkeyEnabled: true,
  screenshotRegionHotkeyEnabled: true,
  screenshotHotkeyAction: 'add',
  screenshotHotkey: 'Ctrl+S',
  screenshotRegionHotkey: 'Ctrl+Shift+S',
  voiceHotkeyEnabled: true,
  uiLanguage: '',
  theme: 'builtin:dark',
  autostart: false,
  animationsLevel: 2,
  animationsGeometry: true,
  animationsStream: true,
  animationsControls: true,
  animationsEffects: true,
};
let monitors = [];
let languages = [];
let themes = [];
let expandedMissing = new Set();
let expandedThemeWarnings = new Set();
let confirmResolver = null;
let confirmSecondaryValue = 'discard';
let editorThemeId = null;
let themeDraft = null;
let themeSavedSnapshot = '';
let themeDirty = false;
let themePreviewActive = false;
let themePreviewTimer = 0;
let themePreviewSeq = 0;
let allowSettingsClose = false;
let langMenuEntryId = null;
let themeMenuEntryId = null;
let recording = false;
let recordingTarget = 'main';
let suspendReady = Promise.resolve();
let promptSaveTimer = 0;
let systemPromptDirty = false;
let cpDragging = false;
let cpPointerId = null;
let cpRaw = 2;
let ctxDragging = false;
let ctxPointerId = null;
let ctxRaw = 0;
let animDragging = false;
let animPointerId = null;
let animRaw = 2;
let animateCategoryNext = false;
let contextPickerList = 'white';
let contextPickerTab = 'windows';
let contextWindows = null;
let contextApps = null;
let contextWindowsLoading = false;
let contextAppsLoading = false;
let contextAppsQuery = '';
let voiceLanguageOptions = [];
let langOpen = false;
let langQuery = '';
let langActive = null;
let langScrollDragging = false;
let providersState = null;
const providerUi = {
  selectedId: '',
  editingModelId: '',
  animateEditorId: '',
  modelsHidden: true,
  filter: '',
  scope: 'all',
  addOpen: false,
  refreshing: false,
  testing: false,
  status: '',
  catalogStatus: '',
  providerError: '',
  catalogError: '',
  testStatus: '',
  testError: '',
  statusTimer: 0,
  catalogStatusTimer: 0,
  disclosures: {
    providers_search: false,
    system_prompt: false,
  },
};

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
    haystack += ' ' + themes.map((theme) => `${themeDisplayName(theme)} ${theme.name} ${theme.id}`).join(' ');
  }
  if (String(group.dataset.setting || '').startsWith('providers') && providersState) {
    haystack += ' ' + providersState.providers.map((p) => `${p.name} ${p.id} ${p.protocol}`).join(' ');
    const current = selectedProvider();
    if (current) haystack += ' ' + current.models.map((m) => `${m.id} ${m.alias} ${m.catalog_name}`).join(' ');
  }
  return matchesTokens(haystack.toLowerCase(), tokens);
}

function groupsOf(id) {
  return settingGroups.filter((group) => group.dataset.cat === id);
}

function syncProviderDisclosures(forceOpen = false) {
  providerDisclosures.forEach((btn) => {
    const section = btn.closest('.setting-group');
    const body = document.getElementById(btn.getAttribute('aria-controls'));
    if (!section || !body) return;
    const open = forceOpen || Boolean(providerUi.disclosures[section.dataset.setting]);
    btn.setAttribute('aria-expanded', String(open));
    Motion.reveal(body, open);
  });
}

function render() {
  const animateCategory = animateCategoryNext;
  animateCategoryNext = false;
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
    settingGroupsContainer.classList.toggle('providers-layout', activeId === 'providers');
    syncProviderDisclosures(tokens.length > 0);
    const hasControls = shown.length > 0;
    settingGroupsContainer.hidden = !hasControls;
    catEmpty.hidden = hasControls;
    catEmpty.textContent = t('settings.empty');
    if (animateCategory) {
      const catHead = document.querySelector('.cat-head');
      catHead?.classList.remove('cat-enter');
      settingGroupsContainer.classList.remove('cat-enter');
      if (catHead) void catHead.offsetWidth;
      else void settingGroupsContainer.offsetWidth;
      catHead?.classList.add('cat-enter');
      if (hasControls) settingGroupsContainer.classList.add('cat-enter');
    }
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

const HOTKEY_FIELDS = {
  main: { btn: hotkeyBtn, value: hotkeyValue, error: hotkeyError, stateKey: 'hotkey', command: 'set_hotkey' },
  voice: {
    btn: voiceHotkeyBtn,
    value: voiceHotkeyValue,
    error: voiceHotkeyError,
    stateKey: 'voiceHotkey',
    command: 'set_voice_hotkey',
    enabledKey: 'voiceHotkeyEnabled',
  },
  screenshot: {
    btn: screenshotHotkeyBtn,
    value: screenshotHotkeyValue,
    error: screenshotHotkeyError,
    stateKey: 'screenshotHotkey',
    command: 'set_screenshot_hotkey',
    kind: 'screen',
    enabledKey: 'screenshotHotkeyEnabled',
  },
  screenshotRegion: {
    btn: screenshotRegionHotkeyBtn,
    value: screenshotRegionHotkeyValue,
    error: screenshotRegionHotkeyError,
    stateKey: 'screenshotRegionHotkey',
    command: 'set_screenshot_hotkey',
    kind: 'region',
    enabledKey: 'screenshotRegionHotkeyEnabled',
  },
};

function hotkeyFieldEnabled(field) {
  return !field.enabledKey || state[field.enabledKey] !== false;
}

function setHotkeyLabel(el, value) {
  el.replaceChildren();
  formatHotkey(value)
    .split(' + ')
    .forEach((part, index) => {
      if (index) {
        const sep = document.createElement('span');
        sep.className = 'hotkey-sep';
        sep.textContent = '+';
        el.append(sep);
      }
      const key = document.createElement('kbd');
      key.textContent = part;
      el.append(key);
    });
}

function renderHotkeyField(target) {
  const field = HOTKEY_FIELDS[target];
  if (!field) return;
  const enabled = hotkeyFieldEnabled(field);
  field.btn.disabled = !enabled;
  if (recording && recordingTarget === target) return;
  field.btn.classList.remove('recording');
  field.btn.setAttribute('aria-pressed', 'false');
  setHotkeyLabel(field.value, state[field.stateKey]);
}

function renderScreenshotAction() {
  screenshotActionButtons.forEach((btn) => {
    const on = btn.dataset.action === state.screenshotHotkeyAction;
    btn.classList.toggle('active', on);
    btn.setAttribute('aria-pressed', String(on));
  });
}

function renderHotkey() {
  Object.keys(HOTKEY_FIELDS).forEach(renderHotkeyField);
}

function showHotkeyError(message, target = recordingTarget) {
  const field = HOTKEY_FIELDS[target];
  if (!field) return;
  field.error.hidden = !message;
  field.error.textContent = message || '';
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
  if (document.activeElement !== systemPromptInput) systemPromptInput.value = state.systemPrompt;
  systemPromptError.hidden = true;
  renderSystemPromptSummary();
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
  renderAnimations();
  renderAutoContextLevel();
  renderAutoContextTypes();
  renderAutoContextScreen();
  renderContextLists();
  screenshotHotkeyToggle.checked = state.screenshotHotkeyEnabled;
  screenshotRegionHotkeyToggle.checked = state.screenshotRegionHotkeyEnabled;
  voiceHotkeyToggle.checked = state.voiceHotkeyEnabled;
  renderScreenshotAction();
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

const BUILTIN_THEME_NAME_KEYS = {
  'builtin:dark': 'settings.theme.builtin_dark',
  'builtin:light': 'settings.theme.builtin_light',
  'builtin:custom': 'settings.theme.builtin_custom',
  'builtin:ocean-dark': 'settings.theme.builtin_ocean_dark',
  'builtin:ocean-light': 'settings.theme.builtin_ocean_light',
  'builtin:violet-dark': 'settings.theme.builtin_violet_dark',
  'builtin:violet-light': 'settings.theme.builtin_violet_light',
  'builtin:amber-dark': 'settings.theme.builtin_amber_dark',
  'builtin:amber-light': 'settings.theme.builtin_amber_light',
  'builtin:mono-dark': 'settings.theme.builtin_mono_dark',
  'builtin:mono-light': 'settings.theme.builtin_mono_light',
};

function themeDisplayName(entry) {
  const key = BUILTIN_THEME_NAME_KEYS[String(entry?.id || '').toLowerCase()];
  return key ? t(key) : entry?.name || '';
}

const MORE_ICON =
  '<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><circle cx="5" cy="12" r="1.7"/><circle cx="12" cy="12" r="1.7"/><circle cx="19" cy="12" r="1.7"/></svg>';
const WARNING_ICON =
  '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3.5 2.8 19.5h18.4Z"/><path d="M12 9.5v4.5M12 16.8h.01"/></svg>';

function sameId(a, b) {
  return String(a || '').toLowerCase() === String(b || '').toLowerCase();
}

function isThemeEditable(id) {
  return sameId(id, 'builtin:custom') || !String(id || '').toLowerCase().startsWith('builtin:');
}

function askConfirm({ title, text, acceptLabel }) {
  return new Promise((resolve) => {
    if (confirmResolver) confirmResolver(false);
    confirmResolver = (value) => resolve(value === true);
    confirmTitle.textContent = title;
    confirmText.textContent = text;
    confirmAccept.textContent = acceptLabel;
    confirmCancel.textContent = t('common.cancel');
    confirmSecondary.hidden = true;
    confirmModal.hidden = false;
    confirmAccept.focus();
  });
}

function askUnsaved({ title, text, acceptLabel, secondaryLabel }) {
  return new Promise((resolve) => {
    if (confirmResolver) confirmResolver(false);
    confirmResolver = (value) => {
      if (value === true) resolve('save');
      else if (value === 'discard') resolve('discard');
      else resolve('cancel');
    };
    confirmTitle.textContent = title;
    confirmText.textContent = text;
    confirmCancel.textContent = t('common.cancel');
    confirmSecondary.textContent = secondaryLabel;
    confirmSecondary.hidden = false;
    confirmAccept.textContent = acceptLabel;
    confirmModal.hidden = false;
    confirmAccept.focus();
  });
}

function finishConfirm(result) {
  confirmModal.hidden = true;
  confirmSecondary.hidden = true;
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
  decorateSettingIcons();
  updateVoiceLanguageLabels();
  if (!SPEECH_SUPPORTED) closeLangDropdown();
  if (document.activeElement !== langInput) syncVoiceLanguageInput();
  renderControls();
  render();
  renderUiLanguages();
  renderThemes();
  renderThemeEditor();
  renderProviders();
}

function showSettingsLoadError(message) {
  if (!settingsLoadError || !settingsLoadErrorText) return;
  settingsLoadErrorText.textContent = message || '';
  settingsLoadError.hidden = !message;
}

async function refreshLanguagesAndSettings() {
  try {
    const [list, settings] = await Promise.all([
      invoke('list_languages'),
      invoke('get_settings'),
    ]);
    languages = Array.isArray(list) ? list : [];
    state.uiLanguage = settings.ui_language || '';
    showSettingsLoadError('');
  } catch (err) {
    console.error('Failed to load languages:', err);
    showSettingsLoadError(t('settings.load_error', { err: String(err) }));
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
  confirmSecondary.addEventListener('click', () => finishConfirm(confirmSecondaryValue));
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
  if (isThemeEditable(entry.id)) {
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
    text: t('settings.theme.delete_text', { name: themeDisplayName(entry), id: entry.id }),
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
  const swatch = document.createElement('span');
  swatch.className = 'theme-swatch';
  swatch.setAttribute('aria-hidden', 'true');
  swatch.style.setProperty('--sw-bg', entry.colors?.bg_canvas || '#0d0c0b');
  swatch.style.setProperty('--sw-surface', entry.colors?.bg_surface || '#161412');
  swatch.style.setProperty('--sw-accent', entry.colors?.accent_solid || '#ff6214');
  swatch.style.setProperty('--sw-text', entry.colors?.text_primary || '#f5f3f0');
  const swSurface = document.createElement('span');
  swSurface.className = 'theme-swatch-surface';
  const swRow = document.createElement('span');
  swRow.className = 'theme-swatch-row';
  const swDot = document.createElement('span');
  swDot.className = 'theme-swatch-dot';
  const swLine = document.createElement('span');
  swLine.className = 'theme-swatch-line';
  swRow.append(swDot, swLine);
  swatch.append(swSurface, swRow);
  const nameEl = document.createElement('span');
  nameEl.className = 'ui-lang-name';
  const displayName = themeDisplayName(entry);
  nameEl.textContent = displayName;
  choice.append(radio, swatch, nameEl);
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
  actions.setAttribute('aria-label', `${t('settings.theme.menu_aria')}: ${displayName}`);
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

function plainFontStack(value) {
  return String(value || '')
    .split(',')
    .map((part) => {
      let name = part.trim();
      if (
        name.length >= 2 &&
        ((name.startsWith('"') && name.endsWith('"')) ||
          (name.startsWith("'") && name.endsWith("'")))
      ) {
        name = name.slice(1, -1).trim();
      }
      return name;
    })
    .filter(Boolean)
    .join(', ');
}

function expandHex6(value) {
  let hex = String(value || '').trim().replace(/^#/, '').toLowerCase();
  if (!/^[0-9a-f]+$/.test(hex)) return '#000000';
  if (hex.length === 3 || hex.length === 4) {
    hex = hex
      .slice(0, 3)
      .split('')
      .map((c) => c + c)
      .join('');
  }
  if (hex.length === 8) hex = hex.slice(0, 6);
  return /^[0-9a-f]{6}$/.test(hex) ? `#${hex}` : '#000000';
}

const THEME_HEX_RE = /^#(?:[0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})$/i;
const THEME_FONT_RE = /^[\p{L}\p{N} _.,'"-]+$/u;

function themeDraftFromEntry(entry) {
  return {
    name: entry.name || 'Custom',
    colors: Object.fromEntries(
      THEME_COLOR_KEYS.map((key) => [key, entry.colors?.[key] || '#000000']),
    ),
    fonts: {
      ui: plainFontStack(entry.font_ui),
      code: plainFontStack(entry.font_code),
      ui_size: Number(entry.ui_size),
      code_size: Number(entry.code_size),
    },
    window: Object.fromEntries(
      THEME_WINDOW_FIELDS.map((field) => [field.key, Number(entry.window?.[field.key])]),
    ),
    spacing: Object.fromEntries(
      THEME_SPACING_FIELDS.map((field) => [field.key, Number(entry.spacing?.[field.key])]),
    ),
  };
}

function getThemeDraftValue(path) {
  const [section, key] = path.split('.');
  return themeDraft?.[section]?.[key];
}

function setThemeDraftValue(path, value) {
  const [section, key] = path.split('.');
  if (!themeDraft?.[section]) return;
  themeDraft[section][key] = value;
}

function markThemeFieldInvalid(input, invalid) {
  input.closest('.theme-field')?.classList.toggle('invalid', invalid);
}

function hasInvalidThemeFields() {
  return Boolean(themeEditorForm.querySelector('.theme-field.invalid'));
}

function showThemeEditorError(message) {
  themeEditorError.hidden = !message;
  themeEditorError.textContent = message || '';
}

function renderThemeDraftWarnings(warnings, missing = []) {
  if (!warnings.length && !missing.length) {
    themeEditorWarnings.hidden = true;
    themeEditorWarnings.innerHTML = '';
    return;
  }
  themeEditorWarnings.hidden = false;
  themeEditorWarnings.innerHTML = '';
  const heading = document.createElement('div');
  heading.className = 'ui-lang-missing-title';
  heading.textContent = [
    warnings.length ? t('settings.theme.warnings_summary', { count: warnings.length }) : '',
    missing.length ? t('settings.theme.incomplete_short', { count: missing.length }) : '',
  ]
    .filter(Boolean)
    .join(' · ');
  themeEditorWarnings.append(heading);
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
    themeEditorWarnings.append(label, list);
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
    themeEditorWarnings.append(label, list);
  }
}

function addThemeEditorSection(titleKey, builder) {
  const section = document.createElement('div');
  section.className = 'theme-editor-section';
  const heading = document.createElement('h3');
  heading.textContent = t(titleKey);
  const grid = document.createElement('div');
  grid.className = 'theme-editor-grid';
  builder(grid);
  section.append(heading, grid);
  themeEditorForm.append(section);
}

function addThemeNumberField(grid, path, labelKey, min, max, step, wide = false) {
  const field = document.createElement('div');
  field.className = `theme-field${wide ? ' wide-field' : ''}`;
  const label = document.createElement('label');
  label.textContent = t(labelKey);
  const inputId = `theme-field-${path.replace('.', '-')}`;
  label.htmlFor = inputId;
  const input = document.createElement('input');
  input.type = 'number';
  input.id = inputId;
  input.min = String(min);
  input.max = String(max);
  input.step = String(step);
  input.value = String(getThemeDraftValue(path));
  input.dataset.themeNumber = path;
  field.append(label, input);
  grid.append(field);
}

function buildThemeEditorForm() {
  themeEditorForm.innerHTML = '';
  if (!themeDraft) return;

  addThemeEditorSection('settings.theme.colors_section', (grid) => {
    THEME_COLOR_KEYS.forEach((key) => {
      const field = document.createElement('div');
      field.className = 'theme-field';
      const label = document.createElement('label');
      label.textContent = t(`settings.theme.fields.${key}`);
      const textId = `theme-color-text-${key}`;
      label.htmlFor = textId;
      const row = document.createElement('div');
      row.className = 'theme-color-row';
      const picker = document.createElement('input');
      picker.type = 'color';
      picker.value = expandHex6(themeDraft.colors[key]);
      picker.dataset.themeColorPicker = key;
      picker.setAttribute('aria-label', label.textContent);
      const text = document.createElement('input');
      text.type = 'text';
      text.id = textId;
      text.maxLength = 9;
      text.spellcheck = false;
      text.autocomplete = 'off';
      text.value = themeDraft.colors[key];
      text.dataset.themeColor = key;
      row.append(picker, text);
      field.append(label, row);
      grid.append(field);
    });
  });

  addThemeEditorSection('settings.theme.fonts_section', (grid) => {
    [
      ['ui', 'font_ui'],
      ['code', 'font_code'],
    ].forEach(([key, labelKey]) => {
      const field = document.createElement('div');
      field.className = 'theme-field wide-field';
      const label = document.createElement('label');
      label.textContent = t(`settings.theme.fields.${labelKey}`);
      const inputId = `theme-font-${key}`;
      label.htmlFor = inputId;
      const input = document.createElement('input');
      input.type = 'text';
      input.id = inputId;
      input.spellcheck = false;
      input.autocomplete = 'off';
      input.value = themeDraft.fonts[key];
      input.dataset.themeFont = key;
      field.append(label, input);
      grid.append(field);
    });
    addThemeNumberField(
      grid,
      'fonts.ui_size',
      'settings.theme.fields.ui_size',
      10,
      32,
      0.5,
    );
    addThemeNumberField(
      grid,
      'fonts.code_size',
      'settings.theme.fields.code_size',
      9,
      28,
      0.5,
    );
  });

  addThemeEditorSection('settings.theme.window_section', (grid) => {
    THEME_WINDOW_FIELDS.forEach((field) => {
      addThemeNumberField(
        grid,
        `window.${field.key}`,
        `settings.theme.fields.${field.key}`,
        field.min,
        field.max,
        field.step,
      );
    });
  });

  addThemeEditorSection('settings.theme.spacing_section', (grid) => {
    THEME_SPACING_FIELDS.forEach((field) => {
      addThemeNumberField(
        grid,
        `spacing.${field.key}`,
        `settings.theme.fields.${field.key}`,
        field.min,
        field.max,
        field.step,
      );
    });
  });
}

function renderThemeEditor() {
  const entry = themes.find((theme) => sameId(theme.id, state.theme));
  if (!entry) {
    themeEditor.hidden = true;
    themeEditorReadonly.hidden = false;
    themeChangeBar.hidden = true;
    return;
  }
  const editable = isThemeEditable(entry.id);
  if (editorThemeId !== entry.id) {
    editorThemeId = entry.id;
    if (editable) {
      themeDraft = themeDraftFromEntry(entry);
      themeSavedSnapshot = JSON.stringify(themeDraft);
    } else {
      themeDraft = null;
      themeSavedSnapshot = '';
    }
    themeDirty = false;
    themePreviewActive = false;
    themeChangeBar.hidden = true;
    showThemeEditorError('');
  }
  themeEditorReadonly.hidden = editable;
  themeEditor.hidden = !editable;
  themeEditorToolbar.hidden = !editable || !sameId(entry.id, 'builtin:custom');
  themeChangeBar.hidden = !editable || !themeDirty;
  if (!editable) {
    themeEditorForm.innerHTML = '';
    renderThemeDraftWarnings([]);
    return;
  }
  if (!themeDraft) {
    themeDraft = themeDraftFromEntry(entry);
    themeSavedSnapshot = JSON.stringify(themeDraft);
    themeDirty = false;
  }
  buildThemeEditorForm();
  renderThemeDraftWarnings(themePreviewActive ? [] : entry.warnings || [], themePreviewActive ? [] : entry.missing || []);
  if (themePreviewActive) {
    const current = Theme.current;
    if (current?.warnings) renderThemeDraftWarnings(current.warnings);
  }
}

function syncThemeDirtyState() {
  themeDirty = Boolean(
    themeDraft && themeSavedSnapshot && JSON.stringify(themeDraft) !== themeSavedSnapshot,
  );
  renderThemeChangeBar();
  if (themeDirty) {
    if (!hasInvalidThemeFields()) scheduleThemePreview();
  } else {
    clearTimeout(themePreviewTimer);
    clearThemePreview();
  }
}

function renderThemeChangeBar() {
  const entry = themes.find((theme) => sameId(theme.id, state.theme));
  const editable = entry ? isThemeEditable(entry.id) : false;
  themeChangeBar.hidden = !editable || !themeDirty;
}

function scheduleThemePreview() {
  clearTimeout(themePreviewTimer);
  themePreviewTimer = setTimeout(applyThemeDraftPreview, 90);
}

async function applyThemeDraftPreview() {
  if (!themeDraft || !themeDirty || hasInvalidThemeFields()) return;
  const content = JSON.stringify(themeDraft);
  const seq = ++themePreviewSeq;
  try {
    const resolved = await invoke('preview_theme', { content });
    if (seq !== themePreviewSeq) return;
    themePreviewActive = true;
    Theme.apply(resolved);
    renderThemeDraftWarnings(resolved.warnings || []);
  } catch (err) {
    if (seq !== themePreviewSeq) return;
    showThemeEditorError(String(err));
  }
}

async function clearThemePreview() {
  if (!themePreviewActive) return;
  const seq = ++themePreviewSeq;
  try {
    const resolved = await invoke('discard_theme_preview');
    if (seq !== themePreviewSeq) return;
    Theme.apply(resolved);
    renderThemeDraftWarnings(resolved.warnings || []);
  } catch {}
  if (seq === themePreviewSeq) themePreviewActive = false;
}

function handleThemeEditorInput(e) {
  if (!themeDraft) return;
  const el = e.target;
  if (!(el instanceof HTMLInputElement)) return;
  if (el.dataset.themeColorPicker) {
    const key = el.dataset.themeColorPicker;
    const text = themeEditorForm.querySelector(`[data-theme-color="${key}"]`);
    if (!text) return;
    const alphaMatch = /^#[0-9a-f]{6}([0-9a-f]{2})$/i.exec(text.value.trim());
    const value = `${el.value}${alphaMatch ? alphaMatch[1] : ''}`.toLowerCase();
    text.value = value;
    themeDraft.colors[key] = value;
    markThemeFieldInvalid(el, false);
  } else if (el.dataset.themeColor) {
    const key = el.dataset.themeColor;
    const value = el.value.trim();
    const valid = THEME_HEX_RE.test(value);
    markThemeFieldInvalid(el, !valid);
    if (valid) {
      themeDraft.colors[key] = value.toLowerCase();
      const picker = themeEditorForm.querySelector(`[data-theme-color-picker="${key}"]`);
      if (picker) picker.value = expandHex6(value);
    }
  } else if (el.dataset.themeFont) {
    const value = el.value.trim();
    const valid = value.length > 0 && THEME_FONT_RE.test(value);
    markThemeFieldInvalid(el, !valid);
    if (valid) themeDraft.fonts[el.dataset.themeFont] = value;
  } else if (el.dataset.themeNumber) {
    const path = el.dataset.themeNumber;
    const number = Number(el.value);
    const min = Number(el.min);
    const max = Number(el.max);
    const valid =
      el.value.trim() !== '' &&
      Number.isFinite(number) &&
      number >= min &&
      number <= max;
    markThemeFieldInvalid(el, !valid);
    if (valid) setThemeDraftValue(path, number);
  } else {
    return;
  }
  const invalid = hasInvalidThemeFields();
  showThemeEditorError(invalid ? t('settings.theme.invalid_fields') : '');
  syncThemeDirtyState();
}

function resetThemeEditorState() {
  clearTimeout(themePreviewTimer);
  themePreviewSeq += 1;
  editorThemeId = null;
  themeDraft = null;
  themeSavedSnapshot = '';
  themeDirty = false;
  themePreviewActive = false;
  themeChangeBar.hidden = true;
}

async function saveThemeDraft() {
  if (!themeDraft || !editorThemeId) return false;
  if (hasInvalidThemeFields()) {
    showThemeEditorError(t('settings.theme.invalid_fields'));
    return false;
  }
  showThemeEditorError('');
  const name = themeDraft.name;
  try {
    const info = await invoke('save_theme', {
      id: editorThemeId,
      content: JSON.stringify(themeDraft),
    });
    resetThemeEditorState();
    await refreshThemesAndSettings();
    showThemeStatus(t('settings.theme.saved', { name: themeDisplayName({ id: info.id, name: info.name || name }) }));
    return true;
  } catch (err) {
    showThemeEditorError(String(err));
    return false;
  }
}

async function discardThemeDraft() {
  clearTimeout(themePreviewTimer);
  themePreviewSeq += 1;
  if (themePreviewActive) {
    try {
      const resolved = await invoke('discard_theme_preview');
      Theme.apply(resolved);
    } catch {}
  }
  themePreviewActive = false;
  const entry = themes.find((theme) => sameId(theme.id, state.theme));
  if (entry && isThemeEditable(entry.id)) {
    themeDraft = themeDraftFromEntry(entry);
    themeSavedSnapshot = JSON.stringify(themeDraft);
  }
  themeDirty = false;
  showThemeEditorError('');
  renderThemeEditor();
}

function resetCustomThemeDraft() {
  if (!themeDraft || !sameId(editorThemeId, 'builtin:custom')) return;
  const dark = themes.find((theme) => sameId(theme.id, 'builtin:dark'));
  if (!dark) return;
  const draft = themeDraftFromEntry(dark);
  draft.name = 'Custom';
  themeDraft = draft;
  showThemeEditorError('');
  buildThemeEditorForm();
  renderThemeDraftWarnings(dark.warnings || [], dark.missing || []);
  syncThemeDirtyState();
}

async function resolveUnsavedTheme() {
  if (!themeDirty) return true;
  const entry = themes.find((theme) => sameId(theme.id, state.theme));
  const choice = await askUnsaved({
    title: t('settings.theme.unsaved_title'),
    text: t('settings.theme.unsaved_text', { name: entry ? themeDisplayName(entry) : '' }),
    acceptLabel: t('settings.theme.save'),
    secondaryLabel: t('settings.theme.unsaved_discard'),
  });
  if (choice === 'save') return saveThemeDraft();
  if (choice === 'discard') {
    await discardThemeDraft();
    return true;
  }
  return false;
}

async function selectTheme(id) {
  const target = themes.find((theme) => sameId(theme.id, id))?.id || id;
  if (sameId(target, state.theme)) return;
  if (!(await resolveUnsavedTheme())) return;
  if (themePreviewActive) await discardThemeDraft();
  clearThemeMessages();
  try {
    await invoke('set_theme', { id: target });
    state.theme = target;
    resetThemeEditorState();
    await Theme.load();
    renderThemes();
    renderThemeEditor();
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
  renderThemeEditor();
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
          name: themeDisplayName(existing),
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
  if (added) showThemeStatus(t('settings.theme.added', { name: themeDisplayName(added) }));
  await refreshThemesAndSettings();
}

function setupThemeControls() {
  openThemeFolder.addEventListener('click', () => {
    invoke('open_themes_folder').catch((err) => showThemeError(String(err)));
  });
  createThemeTemplate.addEventListener('click', createThemeTemplateFlow);
  themeSaveBtn.addEventListener('click', () => saveThemeDraft());
  themeDiscardBtn.addEventListener('click', () => discardThemeDraft());
  themeResetBtn.addEventListener('click', resetCustomThemeDraft);
  themeEditorForm.addEventListener('input', handleThemeEditorInput);
  themeEditorForm.addEventListener('change', handleThemeEditorInput);
  document.addEventListener('mousedown', (e) => {
    if (themeMenu.hidden) return;
    if (themeMenu.contains(e.target) || themeList.contains(e.target.closest('.ui-lang-action'))) return;
    closeThemeMenu();
  });
  window.addEventListener('scroll', closeThemeMenu, true);
  window.addEventListener('resize', closeThemeMenu);
  setupDropZone(themeDrop, handleDroppedThemeFiles);
}

// ---------- Providers & models ----------

const PROVIDER_PROTOCOLS = ['openai_compat', 'openai_responses', 'anthropic_native', 'gemini_native', 'cohere_native'];
const PROVIDER_CATEGORY_ORDER = ['main', 'gateway', 'direct', 'local', 'custom'];
const REASONING_LEVELS = ['off', 'disabled', 'low', 'medium', 'high'];
const CAPABILITY_LABEL_KEYS = {
  supports_images: 'images',
  supports_files: 'files',
  supports_video: 'video',
  supports_audio: 'audio',
  supports_reasoning: 'reasoning',
  supports_web_search: 'web_search',
  supports_streaming: 'streaming',
};
const CAPABILITY_ICONS = {
  supports_images:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="18" height="18" rx="2.5"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="M21 15l-5-5L5 21"/></svg>',
  supports_files:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/></svg>',
  supports_video:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="5" width="14" height="14" rx="2"/><path d="M16 10l6-3v10l-6-3z"/></svg>',
  supports_audio:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>',
  supports_reasoning:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 5a3 3 0 1 0-5.997.125 4 4 0 0 0-2.526 5.77 4 4 0 0 0 .556 6.588A4 4 0 1 0 12 18Z"/><path d="M12 5a3 3 0 1 1 5.997.125 4 4 0 0 1 2.526 5.77 4 4 0 0 1-.556 6.588A4 4 0 1 1 12 18Z"/><path d="M15 13a4.5 4.5 0 0 1-3-4 4.5 4.5 0 0 1-3 4"/><path d="M17.599 6.5a3 3 0 0 0 .399-1.375"/><path d="M6.003 5.125A3 3 0 0 0 6.401 6.5"/><path d="M3.477 10.896a4 4 0 0 1 .585-.396"/><path d="M19.938 10.5a4 4 0 0 1 .585.396"/><path d="M6 18a4 4 0 0 1-1.967-.516"/><path d="M19.967 17.484A4 4 0 0 1 18 18"/></svg>',
  supports_web_search:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></svg>',
  supports_streaming:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M13 2L4 14h7l-1 8 9-12h-7z"/></svg>',
};
const MODEL_CAP_KEYS = Object.keys(CAPABILITY_LABEL_KEYS);
const MODEL_OVERRIDE_KEYS = [...MODEL_CAP_KEYS, 'context_window', 'max_output_tokens'];
const PROVIDER_EYE_ICON =
  '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 12s3.8-6.5 10-6.5S22 12 22 12s-3.8 6.5-10 6.5S2 12 2 12Z"/><circle cx="12" cy="12" r="2.8"/></svg>';
const PROVIDER_EYE_OFF_ICON =
  '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 3l18 18"/><path d="M10.6 6.1A10.7 10.7 0 0 1 12 5.5c6.2 0 10 6.5 10 6.5a17.3 17.3 0 0 1-3.2 4"/><path d="M6.5 7.8C3.8 9.4 2 12 2 12s3.8 6.5 10 6.5c1.3 0 2.5-.3 3.6-.7"/></svg>';
const PROVIDER_CHEVRON_ICON =
  '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 9l6 6 6-6"/></svg>';
const PROVIDER_TRASH_ICON =
  '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 7h16"/><path d="M9 7V4h6v3"/><path d="M6 7l1 13h10l1-13"/><path d="M10 11v5M14 11v5"/></svg>';

function makeEl(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text !== undefined && text !== null) el.textContent = text;
  return el;
}

function providerById(id) {
  return providersState?.providers?.find((p) => p.id === id) || null;
}

function selectedProvider() {
  if (!providersState) return null;
  return providerById(providerUi.selectedId) || providerById(providersState.active_provider) || providersState.providers[0] || null;
}

function providerProtocolLabel(protocol) {
  return t(`settings.providers.protocol.${protocol}`);
}

function providerAuthLabel(provider) {
  if (provider.auth === 'custom') {
    return provider.auth_header || (provider.protocol === 'gemini_native' ? 'x-goog-api-key' : 'X-API-Key');
  }
  if (provider.auth === 'x-api-key') return 'x-api-key';
  return 'Bearer';
}

function modelDisplayName(model) {
  return model.alias || model.catalog_name || model.id;
}

function modelOptionLabel(model) {
  const name = modelDisplayName(model);
  return name === model.id ? model.id : `${name} — ${model.id}`;
}

function capabilityLabel(key) {
  return t(`settings.providers.cap.${CAPABILITY_LABEL_KEYS[key]}`);
}

function capabilityIcon(key, extraClass = '') {
  const el = makeEl(
    'span',
    `model-cap-icon cap-${CAPABILITY_LABEL_KEYS[key]}${extraClass ? ` ${extraClass}` : ''}`,
  );
  el.title = capabilityLabel(key);
  el.setAttribute('aria-label', capabilityLabel(key));
  el.setAttribute('role', 'img');
  el.innerHTML = CAPABILITY_ICONS[key];
  return el;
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

function formatTokenNumber(value) {
  try {
    return Number(value).toLocaleString(I18n.code || undefined);
  } catch {
    return String(value);
  }
}

function headersToText(headers) {
  return Object.entries(headers || {})
    .map(([name, value]) => `${name}: ${value}`)
    .join('\n');
}

function renderSystemPromptSummary() {
  if (!systemPromptSummary) return;
  const value = String(state.systemPrompt || '').trim().replace(/\s+/g, ' ');
  systemPromptSummary.textContent = value
    ? value.length > 42
      ? `${value.slice(0, 42)}…`
      : value
    : t('settings.providers.summary_not_set');
  systemPromptSummary.classList.toggle('on', Boolean(value));
}

function renderProviderMessages() {
  if (!providerStatusEl || !providerErrorEl) return;
  providerStatusEl.textContent = providerUi.status || '';
  providerStatusEl.hidden = !providerUi.status;
  providerErrorEl.textContent = providerUi.providerError || '';
  providerErrorEl.hidden = !providerUi.providerError;
}

function renderCatalogMessages() {
  if (!providerCatalogStatus || !providerCatalogError) return;
  providerCatalogStatus.textContent = providerUi.catalogStatus || '';
  providerCatalogStatus.hidden = !providerUi.catalogStatus;
  providerCatalogError.textContent = providerUi.catalogError || '';
  providerCatalogError.hidden = !providerUi.catalogError;
}

function setProviderNotice(kind, message) {
  if (kind === 'status') {
    providerUi.status = message || '';
    clearTimeout(providerUi.statusTimer);
    if (message) {
      providerUi.statusTimer = setTimeout(() => {
        providerUi.status = '';
        renderProviderMessages();
      }, 2500);
    }
  } else {
    providerUi.providerError = message || '';
  }
  renderProviderMessages();
}

function setCatalogNotice(kind, message) {
  if (kind === 'status') {
    providerUi.catalogStatus = message || '';
    clearTimeout(providerUi.catalogStatusTimer);
    if (message) {
      providerUi.catalogStatusTimer = setTimeout(() => {
        providerUi.catalogStatus = '';
        renderCatalogMessages();
      }, 3000);
    }
  } else {
    providerUi.catalogError = message || '';
  }
  renderCatalogMessages();
}

function applyProviderState(next) {
  if (!next || !Array.isArray(next.providers)) return;
  const previous = providerUi.selectedId || providersState?.active_provider || '';
  providersState = next;
  providerUi.selectedId = next.active_provider;
  providerUi.testStatus = '';
  providerUi.testError = '';
  if (previous && previous !== next.active_provider) {
    providerUi.editingModelId = '';
    providerUi.filter = '';
    providerUi.scope = 'all';
    providerUi.addOpen = false;
    providerUi.modelsHidden = true;
    providerUi.status = '';
    providerUi.providerError = '';
    providerUi.catalogStatus = '';
    providerUi.catalogError = '';
    addModelId.value = '';
    addModelAlias.value = '';
    modelFilter.value = '';
  }
  renderProviders();
}

function renderProviders() {
  if (!providersState) {
    providerSelect.replaceChildren();
    activeModelSelect.replaceChildren();
    providerForm.replaceChildren();
    return;
  }
  const provider = selectedProvider();
  if (!provider) return;
  const scrollHost = document.querySelector('.settings-main');
  const scrollTop = scrollHost ? scrollHost.scrollTop : 0;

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

  activeModelSelect.replaceChildren();
  const visibleModels = provider.models.filter((m) => m.enabled && m.visible);
  const hasEnabledModels = provider.models.some((m) => m.enabled);
  const placeholder = document.createElement('option');
  placeholder.value = '';
  placeholder.textContent = hasEnabledModels
    ? t('settings.providers.model_placeholder')
    : t('settings.providers.no_models_option');
  activeModelSelect.append(placeholder);
  visibleModels.forEach((m) => {
    const option = document.createElement('option');
    option.value = m.id;
    option.textContent = modelOptionLabel(m);
    activeModelSelect.append(option);
  });
  const activeValid = visibleModels.some((m) => m.id === providersState.active_model);
  activeModelSelect.value = activeValid ? providersState.active_model : '';
  activeModelSelect.disabled = visibleModels.length === 0;

  let warning = '';
  if (!activeValid) {
    warning = t('settings.providers.warning_no_model', { provider: provider.name });
  } else if (provider.requires_key && !provider.has_key) {
    warning = t('settings.providers.warning_no_key', { provider: provider.name });
  }
  providersActiveWarning.textContent = warning;
  providersActiveWarning.hidden = !warning;

  renderProviderMessages();
  renderProviderFlags();
  renderConnectionTest();
  renderProviderForm();
  renderCatalog();

  if (scrollHost) {
    requestAnimationFrame(() => {
      scrollHost.scrollTop = scrollTop;
    });
  }
}

function renderSecretStatus() {
  const source = providersState?.secret_status?.source || 'unavailable';
  const key =
    source === 'keyring'
      ? 'settings.providers.secret_storage_keyring'
      : source === 'dpapi'
        ? 'settings.providers.secret_storage_dpapi'
        : 'settings.providers.secret_storage_unavailable';
  [secretStatusEl, searchSecretStatusEl].forEach((el) => {
    if (!el) return;
    el.textContent = t(key);
    el.className = `provider-subhint${source === 'unavailable' ? ' provider-warning' : ''}`;
    el.hidden = false;
  });
}

function renderProviderFlags() {
  if (!providersState) return;
  const provider = selectedProvider();
  const active = provider?.models.find((m) => m.id === providersState.active_model);
  webSearchToggle.checked =
    providersState.global_web_search === true && Boolean(active?.capabilities?.supports_web_search);
  webSearchState.textContent = webSearchToggle.checked ? t('settings.on') : t('settings.off');
  autoDetectToggle.checked = providersState.auto_detect === true;
  autoDetectState.textContent = providersState.auto_detect
    ? t('settings.providers.auto_detect_on')
    : t('settings.providers.auto_detect_off');

  const engine = ['auto', 'native', 'parallel', 'exa'].includes(providersState.web_search_engine)
    ? providersState.web_search_engine
    : 'auto';
  const keys = providersState.search_keys || {};
  const parallel = keys.parallel || { has_key: false, mask: '' };
  const exa = keys.exa || { has_key: false, mask: '' };
  searchEngineSelect.value = engine;
  if (document.activeElement !== searchParallelKey) {
    searchParallelKey.value = '';
    searchParallelKey.placeholder = parallel.has_key
      ? t('settings.providers.api_key_saved_placeholder', { mask: parallel.mask })
      : t('settings.providers.api_key_placeholder');
  }
  if (document.activeElement !== searchExaKey) {
    searchExaKey.value = '';
    searchExaKey.placeholder = exa.has_key
      ? t('settings.providers.api_key_saved_placeholder', { mask: exa.mask })
      : t('settings.providers.api_key_placeholder');
  }
  if (searchParallelDelete) searchParallelDelete.disabled = !parallel.has_key;
  if (searchExaDelete) searchExaDelete.disabled = !exa.has_key;
  let engineWarning = '';
  if (engine === 'parallel' && !parallel.has_key) {
    engineWarning = t('settings.providers.search_engine_warning', { engine: 'Parallel' });
  } else if (engine === 'exa' && !exa.has_key) {
    engineWarning = t('settings.providers.search_engine_warning', { engine: 'Exa' });
  }
  searchEngineWarning.textContent = engineWarning;
  searchEngineWarning.hidden = !engineWarning;
  if (providerSearchSummary) {
    const shortEngine = engine === 'parallel' || engine === 'exa'
      ? (engine === 'parallel' ? 'Parallel' : 'Exa')
      : t(`settings.providers.search_engine_short_${engine}`);
    providerSearchSummary.textContent = webSearchToggle.checked
      ? t('settings.providers.summary_search_on', { engine: shortEngine })
      : t('settings.providers.summary_off');
    providerSearchSummary.classList.toggle('on', webSearchToggle.checked);
  }

  const nativeOk = Boolean(active && active.capabilities.supports_web_search);
  const hasParallel = Boolean(parallel.has_key);
  const hasExa = Boolean(exa.has_key);
  const externalConfigured = engine === 'parallel'
    ? hasParallel
    : engine === 'exa'
      ? hasExa
      : hasParallel || hasExa;
  const usesExternal = engine === 'parallel' || engine === 'exa' || (engine === 'auto' && !nativeOk && externalConfigured);
  let info;
  let warning = false;
  if (!active) {
    info = t('settings.providers.web_search_effective_off_nomodel');
  } else if (!providersState.global_web_search) {
    info = t('settings.providers.web_search_effective_off_global');
  } else if (!nativeOk && !usesExternal) {
    info = t('settings.providers.web_search_effective_off_model');
    warning = true;
  } else {
    info = t('settings.providers.web_search_effective_on', { model: modelDisplayName(active) });
  }
  webSearchInfo.textContent = info;
  webSearchInfo.hidden = false;
  webSearchInfo.classList.toggle('warning', warning);
  renderSecretStatus();
}

function makeProviderField(labelText, control) {
  const field = makeEl('label', 'field');
  field.append(makeEl('span', '', labelText), control);
  return field;
}

function makeProviderInput(id, type, value, placeholder, extraClass = '') {
  const input = document.createElement('input');
  if (id) input.id = id;
  input.type = type;
  input.className = `provider-input${extraClass ? ` ${extraClass}` : ''}`;
  input.value = value ?? '';
  if (placeholder) input.placeholder = placeholder;
  input.autocomplete = 'off';
  input.spellcheck = false;
  return input;
}

function renderProviderForm() {
  const provider = selectedProvider();
  if (!provider) {
    providerForm.replaceChildren();
    return;
  }
  providerConnectionHint.textContent = provider.id === 'custom'
    ? t('settings.providers.connection_hint_custom')
    : t('settings.providers.connection_hint');
  providerForm.replaceChildren();

  const keyLabel = provider.requires_key
    ? t('settings.providers.api_key_label')
    : t('settings.providers.api_key_optional');
  const keyInput = makeProviderInput(
    'provider-api-key',
    'password',
    '',
    provider.has_key
      ? t('settings.providers.api_key_saved_placeholder', { mask: provider.key_mask })
      : t('settings.providers.api_key_placeholder'),
  );
  const keyRow = makeEl('div', 'provider-input-row');
  keyInput.addEventListener('change', () => {
    const value = keyInput.value.trim();
    if (!value) {
      keyInput.value = '';
      return;
    }
    saveSecret(`provider:${provider.id}`, value);
  });
  keyInput.setAttribute('aria-label', keyLabel);
  const keyDelete = makeEl('button', 'ghost-btn provider-inline-btn', t('settings.providers.api_key_delete'));
  keyDelete.type = 'button';
  keyDelete.disabled = !provider.has_key;
  keyDelete.addEventListener('click', () => deleteSecret(`provider:${provider.id}`));
  keyRow.append(keyInput, keyDelete);
  const keyField = makeEl('div', 'field');
  keyField.append(makeEl('span', '', keyLabel), keyRow);
  providerForm.append(keyField);

  const basePlaceholder = provider.default_base_url
    ? t('settings.providers.base_url_placeholder', { url: provider.default_base_url })
    : t('settings.providers.base_url_required');
  const baseInput = makeProviderInput(
    'provider-base-url',
    'url',
    provider.base_url,
    basePlaceholder,
  );
  baseInput.addEventListener('change', () => saveProviderFields({ baseUrl: baseInput.value }));
  providerForm.append(makeProviderField(t('settings.providers.base_url_label'), baseInput));

  if (provider.id === 'custom') {
    const selectRow = makeEl('div', 'provider-select-row');
    const protocolSelect = document.createElement('select');
    protocolSelect.id = 'provider-protocol';
    PROVIDER_PROTOCOLS.forEach((protocol) => {
      const option = document.createElement('option');
      option.value = protocol;
      option.textContent = providerProtocolLabel(protocol);
      protocolSelect.append(option);
    });
    protocolSelect.value = provider.protocol;
    protocolSelect.addEventListener('change', () => saveProviderFields({ protocol: protocolSelect.value }));
    selectRow.append(makeProviderField(t('settings.providers.protocol_label'), protocolSelect));

    const authSelect = document.createElement('select');
    authSelect.id = 'provider-auth';
    [
      ['bearer', t('settings.providers.auth_bearer')],
      ['x-api-key', t('settings.providers.auth_x_api_key')],
      ['custom', t('settings.providers.auth_custom')],
    ].forEach(([value, label]) => {
      const option = document.createElement('option');
      option.value = value;
      option.textContent = label;
      authSelect.append(option);
    });
    authSelect.value = provider.auth;
    authSelect.addEventListener('change', () => saveProviderFields({ auth: authSelect.value }));
    selectRow.append(makeProviderField(t('settings.providers.auth_label'), authSelect));
    providerForm.append(selectRow);

    if (provider.auth === 'custom') {
      const authHeaderInput = makeProviderInput(
        'provider-auth-header',
        'text',
        provider.auth_header,
        provider.protocol === 'gemini_native'
          ? 'x-goog-api-key'
          : t('settings.providers.auth_header_placeholder'),
      );
      authHeaderInput.addEventListener('change', () =>
        saveProviderFields({ authHeader: authHeaderInput.value }),
      );
      providerForm.append(makeProviderField(t('settings.providers.auth_header_label'), authHeaderInput));
    }

    const headersArea = document.createElement('textarea');
    headersArea.id = 'provider-headers';
    headersArea.className = 'provider-input provider-headers';
    headersArea.rows = 2;
    headersArea.value = headersToText(provider.headers);
    headersArea.placeholder = 'X-Custom-Header: value';
    headersArea.spellcheck = false;
    headersArea.addEventListener('change', () => {
      const parsed = parseHeadersText(headersArea.value);
      if (!parsed.ok) {
        setProviderNotice('error', t('settings.providers.headers_invalid', { line: parsed.line }));
        return;
      }
      saveProviderFields({ headers: parsed.value });
    });
    const headersLabelText = t('settings.providers.headers_label');
    headersArea.setAttribute('aria-label', headersLabelText);
    const headersField = makeEl('div', 'field');
    headersField.append(
      makeEl('span', '', headersLabelText),
      headersArea,
      makeEl('p', 'provider-subhint', t('settings.providers.headers_hint')),
    );
    providerForm.append(headersField);
  } else {
    const metaRow = makeEl('div', 'provider-meta-row');
    metaRow.append(
      makeEl(
        'span',
        'provider-meta-chip',
        `${t('settings.providers.protocol_label')}: ${providerProtocolLabel(provider.protocol)}`,
      ),
      makeEl(
        'span',
        'provider-meta-chip',
        `${t('settings.providers.auth_label')}: ${providerAuthLabel(provider)}`,
      ),
    );
    providerForm.append(metaRow);
  }
}

function readProviderFormPatch() {
  const provider = selectedProvider();
  if (!provider) return null;
  const baseEl = document.getElementById('provider-base-url');
  const patch = {
    baseUrl: baseEl ? baseEl.value : provider.base_url,
  };
  if (provider.id === 'custom') {
    const protocolEl = document.getElementById('provider-protocol');
    const authEl = document.getElementById('provider-auth');
    const authHeaderEl = document.getElementById('provider-auth-header');
    const headersEl = document.getElementById('provider-headers');
    patch.protocol = protocolEl ? protocolEl.value : provider.protocol;
    patch.auth = authEl ? authEl.value : provider.auth;
    patch.authHeader = authHeaderEl ? authHeaderEl.value : provider.auth_header;
    if (headersEl) {
      const parsed = parseHeadersText(headersEl.value);
      if (!parsed.ok) {
        setCatalogNotice('error', t('settings.providers.headers_invalid', { line: parsed.line }));
        return null;
      }
      patch.headers = parsed.value;
    }
  }
  return patch;
}

async function saveProviderFields(patch, { silent = false } = {}) {
  const provider = selectedProvider();
  if (!provider) return false;
  providerUi.providerError = '';
  renderProviderMessages();
  const has = (key) => Object.prototype.hasOwnProperty.call(patch, key);
  try {
    const next = await invoke('save_provider', {
      providerId: provider.id,
      apiKey: null,
      baseUrl: has('baseUrl') ? patch.baseUrl : null,
      protocol: has('protocol') ? patch.protocol : null,
      auth: has('auth') ? patch.auth : null,
      authHeader: has('authHeader') ? patch.authHeader : null,
      headers: has('headers') ? patch.headers : null,
    });
    applyProviderState(next);
    if (!silent) setProviderNotice('status', t('settings.providers.saved'));
    return true;
  } catch (err) {
    setProviderNotice('error', String(err));
    return false;
  }
}

async function saveSecret(key, value) {
  providerUi.providerError = '';
  renderProviderMessages();
  try {
    const next = await invoke('set_secret', { key, value });
    if (key === 'search:parallel') searchParallelKey.value = '';
    if (key === 'search:exa') searchExaKey.value = '';
    applyProviderState(next);
    setProviderNotice('status', t('settings.providers.saved'));
    return true;
  } catch (err) {
    setProviderNotice('error', String(err));
    return false;
  }
}

async function deleteSecret(key) {
  providerUi.providerError = '';
  renderProviderMessages();
  try {
    const next = await invoke('delete_secret', { key });
    if (key === 'search:parallel') searchParallelKey.value = '';
    if (key === 'search:exa') searchExaKey.value = '';
    applyProviderState(next);
    setProviderNotice('status', t('settings.providers.saved'));
    return true;
  } catch (err) {
    setProviderNotice('error', String(err));
    return false;
  }
}

async function persistCurrentProviderForm() {
  const patch = readProviderFormPatch();
  if (!patch) return false;
  return saveProviderFields(patch, { silent: true });
}

async function setActiveModel(providerId, modelId) {
  providerUi.providerError = '';
  renderProviderMessages();
  try {
    const next = await invoke('set_active_model', { providerId, modelId });
    applyProviderState(next);
  } catch (err) {
    setProviderNotice('error', String(err));
    renderProviders();
  }
}

function selectProvider(providerId) {
  const provider = providerById(providerId);
  if (!provider) return;
  const nextModel = provider.models.find((m) => m.enabled && m.visible) || null;
  setActiveModel(provider.id, nextModel ? nextModel.id : '');
}

async function saveProviderOptions(patch) {
  if (!providersState) return;
  const nextWeb = Object.prototype.hasOwnProperty.call(patch, 'globalWebSearch')
    ? patch.globalWebSearch
    : providersState.global_web_search;
  const nextAuto = Object.prototype.hasOwnProperty.call(patch, 'autoDetect')
    ? patch.autoDetect
    : providersState.auto_detect;
  providerUi.providerError = '';
  renderProviderMessages();
  try {
    const next = await invoke('set_provider_options', {
      autoDetect: nextAuto,
      globalWebSearch: nextWeb,
    });
    applyProviderState(next);
  } catch (err) {
    setProviderNotice('error', String(err));
    renderProviders();
  }
}

async function saveSearchOptions(patch) {
  if (!providersState) return;
  providerUi.providerError = '';
  renderProviderMessages();
  try {
    const next = await invoke('set_search_options', {
      engine: patch.engine ?? providersState.web_search_engine ?? 'auto',
      parallelKey: Object.prototype.hasOwnProperty.call(patch, 'parallelKey') ? patch.parallelKey : null,
      exaKey: Object.prototype.hasOwnProperty.call(patch, 'exaKey') ? patch.exaKey : null,
    });
    applyProviderState(next);
  } catch (err) {
    setProviderNotice('error', String(err));
    renderProviders();
  }
}

async function updateModel(providerId, modelId, update) {
  providerUi.providerError = '';
  try {
    const next = await invoke('update_model', { providerId, modelId, update });
    applyProviderState(next);
    return true;
  } catch (err) {
    renderProviders();
    setProviderNotice('error', String(err));
    return false;
  }
}

async function deleteModel(providerId, modelId) {
  const provider = providerById(providerId);
  const model = provider?.models.find((m) => m.id === modelId);
  if (!provider || !model) return;
  const ok = await askConfirm({
    title: t('settings.providers.model_delete_title'),
    text: t('settings.providers.model_delete_text', {
      model: modelDisplayName(model),
      provider: provider.name,
    }),
    acceptLabel: t('common.delete'),
  });
  if (!ok) return;
  providerUi.catalogError = '';
  renderCatalogMessages();
  try {
    const next = await invoke('delete_model', { providerId, modelId });
    if (providerUi.editingModelId === modelId) providerUi.editingModelId = '';
    applyProviderState(next);
    setCatalogNotice('status', t('settings.providers.deleted', { model: modelDisplayName(model) }));
  } catch (err) {
    setCatalogNotice('error', String(err));
  }
}

async function refreshModels() {
  const provider = selectedProvider();
  if (!provider || providerUi.refreshing) return;
  providerUi.catalogError = '';
  providerUi.catalogStatus = '';
  renderCatalogMessages();
  const saved = await persistCurrentProviderForm();
  if (!saved) return;
  providerUi.refreshing = true;
  renderCatalog();
  try {
    const next = await invoke('refresh_provider_models', { providerId: provider.id });
    applyProviderState(next);
    const current = selectedProvider();
    const count = current ? current.models.filter((m) => m.in_catalog).length : 0;
    setCatalogNotice('status', t('settings.providers.refresh_done', { count }));
  } catch (err) {
    setCatalogNotice('error', String(err));
  } finally {
    providerUi.refreshing = false;
    renderCatalog();
  }
}

async function addCustomModelFromForm() {
  const provider = selectedProvider();
  if (!provider) return;
  providerUi.catalogError = '';
  renderCatalogMessages();
  const id = addModelId.value.trim();
  const alias = addModelAlias.value.trim();
  if (!id) {
    addModelId.focus();
    return;
  }
  try {
    const next = await invoke('add_custom_model', {
      providerId: provider.id,
      modelId: id,
      alias: alias || null,
    });
    providerUi.addOpen = false;
    providerUi.modelsHidden = false;
    providerUi.filter = '';
    providerUi.editingModelId = id;
    addModelId.value = '';
    addModelAlias.value = '';
    modelFilter.value = '';
    applyProviderState(next);
    setCatalogNotice('status', t('settings.providers.added', { model: id }));
    requestAnimationFrame(() => {
      const row = [...modelList.querySelectorAll('.model-item')].find((el) => el.dataset.modelId === id);
      if (row) row.scrollIntoView({ block: 'nearest' });
    });
  } catch (err) {
    setCatalogNotice('error', String(err));
  }
}

function renderConnectionTest() {
  if (!testConnectionBtn) return;
  testConnectionBtn.disabled = providerUi.testing || !providersState;
  testConnectionBtn.textContent = t(
    providerUi.testing
      ? 'settings.providers.testing'
      : 'settings.providers.test_connection',
  );
  if (testConnectionStatus) {
    testConnectionStatus.textContent = providerUi.testStatus || '';
    testConnectionStatus.hidden = !providerUi.testStatus;
  }
  if (testConnectionError) {
    testConnectionError.textContent = providerUi.testError || '';
    testConnectionError.hidden = !providerUi.testError;
  }
}

async function testProviderConnection() {
  if (providerUi.testing || !providersState) return;
  const provider = selectedProvider();
  if (!provider) return;
  providerUi.testStatus = '';
  providerUi.testError = '';
  renderConnectionTest();
  const keyEl = document.getElementById('provider-api-key');
  if (keyEl && keyEl.value.trim()) {
    const savedKey = await saveSecret(`provider:${provider.id}`, keyEl.value.trim());
    if (!savedKey) return;
  }
  if (!(await persistCurrentProviderForm())) return;
  providerUi.testing = true;
  renderConnectionTest();
  try {
    const result = await invoke('test_provider_connection');
    providerUi.testStatus = t('settings.providers.test_ok', {
      model: result.model,
      ms: result.latency_ms,
    });
  } catch (err) {
    providerUi.testError = t('settings.providers.test_failed', { err: String(err) });
  } finally {
    providerUi.testing = false;
    renderConnectionTest();
  }
}

function renderCatalog() {
  const provider = selectedProvider();
  if (!provider || !providersState) return;
  refreshModelsBtn.disabled = providerUi.refreshing;
  refreshModelsBtn.textContent = providerUi.refreshing
    ? t('settings.providers.loading')
    : t(provider.catalog_updated_at ? 'settings.providers.refresh_list' : 'settings.providers.load_list');
  toggleModelsBtn.textContent = t(providerUi.modelsHidden ? 'settings.providers.show_list' : 'settings.providers.hide_list');
  toggleModelsBtn.setAttribute('aria-expanded', String(!providerUi.modelsHidden));
  addModelToggle.textContent = t('settings.providers.add_model');
  Motion.reveal(addModelForm, providerUi.addOpen);
  if (provider.catalog_updated_at) {
    const count = provider.models.filter((m) => m.in_catalog).length;
    let date = '';
    try {
      date = new Date(provider.catalog_updated_at * 1000).toLocaleString(I18n.code || undefined);
    } catch {
      date = new Date(provider.catalog_updated_at * 1000).toISOString();
    }
    catalogMeta.textContent = t('settings.providers.catalog_meta', { count, date });
  } else {
    catalogMeta.textContent = t('settings.providers.catalog_not_loaded');
  }
  Motion.reveal(modelsPanel, !providerUi.modelsHidden);
  if (modelFilter.value !== providerUi.filter) modelFilter.value = providerUi.filter;
  if (modelScopeAll && modelScopeSelector) {
    const selectorOn = providerUi.scope === 'selector';
    modelScopeAll.classList.toggle('active', !selectorOn);
    modelScopeAll.setAttribute('aria-pressed', String(!selectorOn));
    modelScopeSelector.classList.toggle('active', selectorOn);
    modelScopeSelector.setAttribute('aria-pressed', String(selectorOn));
  }
  renderCatalogMessages();
  renderModelList();
}

function renderModelList() {
  const provider = selectedProvider();
  if (!provider) {
    modelList.replaceChildren();
    if (modelListMeta) modelListMeta.textContent = '';
    return;
  }
  modelList.replaceChildren();
  const query = providerUi.filter.trim().toLowerCase();
  const selectorOnly = providerUi.scope === 'selector';
  const inSelector = (m) => m.enabled && m.visible;
  const visible = provider.models.filter((m) => {
    if (selectorOnly && !inSelector(m)) return false;
    if (!query) return true;
    return `${m.id} ${m.alias || ''} ${m.catalog_name || ''}`.toLowerCase().includes(query);
  });
  if (modelListMeta) {
    const selectedCount = provider.models.filter(inSelector).length;
    modelListMeta.textContent = provider.models.length
      ? t('settings.providers.models_count', {
          shown: visible.length,
          total: provider.models.length,
          selected: selectedCount,
        })
      : '';
  }
  if (!provider.models.length) {
    modelList.append(makeEl('p', 'models-empty', t('settings.providers.catalog_empty')));
    return;
  }
  if (!visible.length) {
    const key = query
      ? 'settings.providers.models_empty_filter'
      : 'settings.providers.models_empty_selector';
    modelList.append(makeEl('p', 'models-empty', t(key)));
    return;
  }
  visible.forEach((model) => modelList.append(buildModelRow(provider, model)));
}

function makeSwitchControl(labelText, checked, onChange) {
  const label = makeEl('label', 'switch model-switch');
  const input = document.createElement('input');
  input.type = 'checkbox';
  input.checked = checked;
  input.addEventListener('change', () => onChange(input.checked));
  label.append(input, makeEl('span', 'switch-track'), makeEl('span', 'switch-text', labelText));
  return label;
}

function buildModelEditor(provider, model) {
  const editor = makeEl('div', 'model-editor');
  const overrides = model.overrides || {};
  const caps = model.capabilities || {};
  const hasOverrides = MODEL_OVERRIDE_KEYS.some((key) => overrides[key] !== null && overrides[key] !== undefined);

  const switches = makeEl('div', 'model-switches');
  switches.append(
    makeSwitchControl(t('settings.providers.model_enabled'), model.enabled, (checked) =>
      updateModel(provider.id, model.id, { enabled: checked }),
    ),
    makeSwitchControl(t('settings.providers.model_visible'), model.visible, (checked) =>
      updateModel(provider.id, model.id, { visible: checked }),
    ),
  );
  editor.append(switches);
  editor.append(makeEl('p', 'provider-subhint', t('settings.providers.model_visible_hint')));

  const aliasField = makeProviderField(
    t('settings.providers.model_alias_label'),
    makeProviderInput('', 'text', model.alias, '', 'model-alias-input'),
  );
  const aliasInput = aliasField.querySelector('input');
  aliasInput.placeholder = t('settings.providers.model_alias_placeholder');
  aliasInput.addEventListener('change', () => {
    const value = aliasInput.value.trim();
    updateModel(provider.id, model.id, { alias: value });
  });
  editor.append(aliasField);

  const levelSelect = document.createElement('select');
  const reasoningLevels = reasoningLevelsFor(model);
  reasoningLevels.forEach((level) => {
    const option = document.createElement('option');
    option.value = level;
    option.textContent = reasoningLabel(level);
    levelSelect.append(option);
  });
  levelSelect.value = reasoningLevels.includes(model.reasoning_level) ? model.reasoning_level : 'off';
  levelSelect.disabled = !caps.supports_reasoning;
  levelSelect.addEventListener('change', () =>
    updateModel(provider.id, model.id, { reasoning_level: levelSelect.value }),
  );
  editor.append(makeProviderField(t('settings.providers.model_level'), levelSelect));
  if (!caps.supports_reasoning) {
    editor.append(makeEl('p', 'provider-subhint', t('settings.providers.model_reasoning_disabled')));
  }

  editor.append(makeEl('div', 'model-editor-title', t('settings.providers.caps_title')));
  editor.append(makeEl('p', 'provider-subhint', t('settings.providers.caps_hint')));
  const capGrid = makeEl('div', 'model-cap-grid');
  MODEL_CAP_KEYS.forEach((key) => {
    const overridden = overrides[key] !== null && overrides[key] !== undefined;
    const capLabel = makeEl('label', `model-cap${overridden ? ' overridden' : ''}`);
    if (overridden) capLabel.title = t('settings.providers.cap.overridden');
    const input = document.createElement('input');
    input.type = 'checkbox';
    input.checked = Boolean(caps[key]);
    input.addEventListener('change', () =>
      updateModel(provider.id, model.id, { set_overrides: { [key]: input.checked } }),
    );
    capLabel.append(input, capabilityIcon(key, 'small'), makeEl('span', '', capabilityLabel(key)));
    capGrid.append(capLabel);
  });
  editor.append(capGrid);

  const limits = makeEl('div', 'model-limits');
  const makeLimitField = (key, labelKey) => {
    const autoValue = caps[key];
    const placeholder = autoValue
      ? t('settings.providers.cap.auto_value', { value: formatTokenNumber(autoValue) })
      : t('settings.providers.cap.auto_unset');
    const input = makeProviderInput('', 'number', overrides[key] ?? '', placeholder, 'model-limit-input');
    input.min = '1';
    input.step = '1';
    input.addEventListener('change', () => {
      const raw = input.value.trim();
      if (!raw) {
        updateModel(provider.id, model.id, { clear_overrides: [key] });
        return;
      }
      const value = Number(raw);
      if (!Number.isInteger(value) || value <= 0) {
        setProviderNotice('error', t('error.model_limit'));
        renderProviders();
        return;
      }
      updateModel(provider.id, model.id, { set_overrides: { [key]: value } });
    });
    return makeProviderField(t(labelKey), input);
  };
  limits.append(
    makeLimitField('context_window', 'settings.providers.cap.context_window'),
    makeLimitField('max_output_tokens', 'settings.providers.cap.max_output'),
  );
  editor.append(limits);

  if (hasOverrides) {
    const resetBtn = makeEl('button', 'ghost-btn model-reset-btn', t('settings.providers.cap.reset_overrides'));
    resetBtn.type = 'button';
    resetBtn.addEventListener('click', () =>
      updateModel(provider.id, model.id, { reset_overrides: true }),
    );
    editor.append(resetBtn);
  }
  return editor;
}

function buildModelRow(provider, model) {
  const active = providersState.active_provider === provider.id && providersState.active_model === model.id;
  const open = providerUi.editingModelId === model.id;
  const caps = model.capabilities || {};
  const item = makeEl('div', `model-item${active ? ' active' : ''}${open ? ' open' : ''}`);
  item.dataset.modelId = model.id;

  const head = makeEl('div', 'model-head');
  const useBtn = makeEl('button', 'model-use');
  useBtn.type = 'button';
  useBtn.title = t('settings.providers.model_use');
  useBtn.setAttribute('aria-label', t('settings.providers.model_use'));
  useBtn.setAttribute('aria-pressed', String(active));
  useBtn.innerHTML = '<span class="model-use-dot" aria-hidden="true"></span>';
  useBtn.addEventListener('click', () => {
    if (!active) setActiveModel(provider.id, model.id);
  });
  head.append(useBtn);

  const info = makeEl('div', 'model-info');
  const titleRow = makeEl('div', 'model-title-row');
  titleRow.append(makeEl('span', 'model-title', modelDisplayName(model)));
  if (active) titleRow.append(makeEl('span', 'model-badge active', t('settings.providers.model_badge_active')));
  if (model.is_custom) titleRow.append(makeEl('span', 'model-badge', t('settings.providers.model_badge_custom')));
  if (model.in_catalog === false) {
    titleRow.append(makeEl('span', 'model-badge', t('settings.providers.model_badge_not_in_catalog')));
  }
  if (!model.enabled) titleRow.append(makeEl('span', 'model-badge warning', t('settings.providers.model_disabled')));
  info.append(titleRow);
  if (modelDisplayName(model) !== model.id) info.append(makeEl('div', 'model-id', model.id));
  head.append(info);

  const actions = makeEl('div', 'model-actions');
  const eyeBtn = makeEl('button', `model-icon-btn model-eye${model.visible ? ' on' : ''}`);
  eyeBtn.type = 'button';
  eyeBtn.title = t(model.visible ? 'settings.providers.model_hide_quick' : 'settings.providers.model_show_quick');
  eyeBtn.setAttribute('aria-label', eyeBtn.title);
  eyeBtn.setAttribute('aria-pressed', String(model.visible));
  eyeBtn.innerHTML = model.visible ? PROVIDER_EYE_ICON : PROVIDER_EYE_OFF_ICON;
  eyeBtn.addEventListener('click', () =>
    updateModel(provider.id, model.id, { visible: !model.visible }),
  );
  const deleteBtn = makeEl('button', 'model-icon-btn model-delete-btn');
  deleteBtn.type = 'button';
  deleteBtn.title = t('settings.providers.model_delete');
  deleteBtn.setAttribute('aria-label', t('settings.providers.model_delete'));
  deleteBtn.innerHTML = PROVIDER_TRASH_ICON;
  deleteBtn.addEventListener('click', () => deleteModel(provider.id, model.id));
  const editBtn = makeEl('button', 'model-icon-btn model-edit-toggle');
  editBtn.type = 'button';
  editBtn.title = t('settings.providers.model_edit');
  editBtn.setAttribute('aria-label', t('settings.providers.model_edit'));
  editBtn.setAttribute('aria-expanded', String(open));
  editBtn.innerHTML = PROVIDER_CHEVRON_ICON;
  editBtn.addEventListener('click', () => {
    providerUi.editingModelId = open ? '' : model.id;
    providerUi.animateEditorId = open ? '' : model.id;
    renderModelList();
  });
  actions.append(eyeBtn, deleteBtn, editBtn);
  head.append(actions);
  item.append(head);

  const summary = makeEl('div', 'model-summary');
  const activeCaps = MODEL_CAP_KEYS.filter((key) => caps[key]);
  if (activeCaps.length) {
    activeCaps.forEach((key) => summary.append(capabilityIcon(key)));
  } else {
    summary.append(makeEl('span', 'model-chip muted', t('settings.providers.caps_none')));
  }
  if (caps.supports_reasoning) {
    summary.append(makeEl('span', 'model-chip level', `${t('settings.providers.model_level')}: ${reasoningLabel(model.reasoning_level)}`));
  }
  item.append(summary);

  if (open) {
    const editor = buildModelEditor(provider, model);
    item.append(editor);
    if (providerUi.animateEditorId === model.id) {
      providerUi.animateEditorId = '';
      if (Motion.allows('controls', 2) && typeof editor.animate === 'function') {
        const height = editor.scrollHeight;
        if (height) {
          editor.style.overflow = 'hidden';
          const anim = editor.animate(
            [
              { height: '0px', opacity: 0, transform: Motion.maxOnly('controls') ? 'translateY(-4px)' : 'none' },
              { height: `${height}px`, opacity: 1, transform: 'none' },
            ],
            { duration: Motion.maxOnly('controls') ? 230 : 160, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
          );
          anim.onfinish = () => {
            editor.style.height = '';
            editor.style.overflow = '';
          };
        }
      }
    }
  }
  return item;
}

function setupProviderControls() {
  providerSelect.addEventListener('change', () => selectProvider(providerSelect.value));
  activeModelSelect.addEventListener('change', () => {
    const provider = selectedProvider();
    if (provider) setActiveModel(provider.id, activeModelSelect.value);
  });
  webSearchToggle.addEventListener('change', () =>
    saveProviderOptions({ globalWebSearch: webSearchToggle.checked }),
  );
  autoDetectToggle.addEventListener('change', () =>
    saveProviderOptions({ autoDetect: autoDetectToggle.checked }),
  );
  searchEngineSelect.addEventListener('change', () =>
    saveSearchOptions({ engine: searchEngineSelect.value }),
  );
  searchParallelKey.addEventListener('change', () => {
    const value = searchParallelKey.value.trim();
    if (!value) {
      searchParallelKey.value = '';
      return;
    }
    saveSecret('search:parallel', value);
  });
  searchExaKey.addEventListener('change', () => {
    const value = searchExaKey.value.trim();
    if (!value) {
      searchExaKey.value = '';
      return;
    }
    saveSecret('search:exa', value);
  });
  searchParallelDelete?.addEventListener('click', () => deleteSecret('search:parallel'));
  searchExaDelete?.addEventListener('click', () => deleteSecret('search:exa'));
  testConnectionBtn?.addEventListener('click', testProviderConnection);
  openOnboardingBtn?.addEventListener('click', async () => {
    onboardingError.hidden = true;
    onboardingError.textContent = '';
    try {
      await invoke('open_onboarding_window');
    } catch (err) {
      onboardingError.textContent = String(err);
      onboardingError.hidden = false;
    }
  });
  refreshModelsBtn.addEventListener('click', refreshModels);
  toggleModelsBtn.addEventListener('click', () => {
    providerUi.modelsHidden = !providerUi.modelsHidden;
    renderCatalog();
  });
  addModelToggle.addEventListener('click', () => {
    providerUi.addOpen = !providerUi.addOpen;
    renderCatalog();
    if (providerUi.addOpen) addModelId.focus();
  });
  addModelCancel.addEventListener('click', () => {
    providerUi.addOpen = false;
    addModelId.value = '';
    addModelAlias.value = '';
    renderCatalog();
  });
  addModelSubmit.addEventListener('click', addCustomModelFromForm);
  addModelId.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      addCustomModelFromForm();
    }
  });
  [addModelId, addModelAlias].forEach((input) => {
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && input === addModelAlias) {
        e.preventDefault();
        addCustomModelFromForm();
      }
    });
  });
  modelFilter.addEventListener('input', () => {
    providerUi.filter = modelFilter.value;
    renderModelList();
  });
  modelScopeAll?.addEventListener('click', () => {
    providerUi.scope = 'all';
    renderCatalog();
  });
  modelScopeSelector?.addEventListener('click', () => {
    providerUi.scope = 'selector';
    renderCatalog();
  });
  providerDisclosures.forEach((btn) => {
    btn.addEventListener('click', () => {
      const section = btn.closest('.setting-group');
      if (!section) return;
      const key = section.dataset.setting;
      providerUi.disclosures[key] = !providerUi.disclosures[key];
      syncProviderDisclosures();
    });
  });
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

function setAnimSliderPos(uiLevel) {
  const pct = ((Math.min(4, Math.max(1, uiLevel)) - 1) / 3) * 100;
  animThumb.style.left = `${pct}%`;
  animFill.style.width = `${pct}%`;
}

function setAnimSliderMarks(uiLevel) {
  animDots.forEach((dot) => {
    const l = Number(dot.dataset.level);
    dot.classList.toggle('on', l <= uiLevel);
    dot.classList.toggle('current', l === uiLevel);
  });
  animLabels.forEach((label) => {
    const l = Number(label.dataset.level);
    label.classList.toggle('on', l <= uiLevel);
    label.classList.toggle('current', l === uiLevel);
  });
}

function renderAnimations() {
  const uiLevel = Math.min(4, Math.max(1, Math.round(Number(state.animationsLevel) + 1)));
  state.animationsLevel = uiLevel - 1;
  const info = ANIMATION_LEVELS[uiLevel];
  const name = t(info.nameKey);
  animLevel.textContent = t('settings.animations.level', { level: uiLevel });
  animName.textContent = name;
  animDesc.textContent = t(info.descKey);
  animTrack.setAttribute('aria-valuenow', String(uiLevel));
  animTrack.setAttribute('aria-valuetext', t('settings.animations.valuetext', { level: uiLevel, name }));
  setAnimSliderMarks(uiLevel);
  if (!animDragging) setAnimSliderPos(uiLevel);
  animGeometryToggle.checked = state.animationsGeometry;
  animStreamToggle.checked = state.animationsStream;
  animControlsToggle.checked = state.animationsControls;
  animEffectsToggle.checked = state.animationsEffects;
  animGeometryToggle.disabled = uiLevel <= 2;
  animStreamToggle.disabled = uiLevel <= 2;
  animEffectsToggle.disabled = uiLevel <= 2;
  animControlsToggle.disabled = uiLevel <= 1;
}

function applyAnimationsState(next) {
  if (!next || typeof next !== 'object') return;
  state.animationsLevel = Math.min(3, Math.max(0, Number(next.level) || 0));
  state.animationsGeometry = next.geometry !== false;
  state.animationsStream = next.stream !== false;
  state.animationsControls = next.controls !== false;
  state.animationsEffects = next.effects !== false;
}

function saveAnimations() {
  const payload = {
    level: state.animationsLevel,
    geometry: state.animationsGeometry,
    stream: state.animationsStream,
    controls: state.animationsControls,
    effects: state.animationsEffects,
  };
  invoke('set_animations', payload)
    .then((next) => {
      applyAnimationsState(next);
      Motion.apply(next);
      renderAnimations();
    })
    .catch((err) => console.error('Failed to save animation settings:', err));
}

function commitAnimationsLevel(uiLevel) {
  const next = Math.min(4, Math.max(1, Math.round(uiLevel)));
  const changed = next - 1 !== state.animationsLevel;
  state.animationsLevel = next - 1;
  renderAnimations();
  if (changed) saveAnimations();
}

function animRawFromX(clientX) {
  const rect = animTrack.getBoundingClientRect();
  const t = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
  return t * 3;
}

function animMagneticPos(raw) {
  const nearest = Math.round(raw);
  const dist = Math.abs(raw - nearest);
  if (dist >= 0.5) return raw;
  const pull = (1 - dist / 0.5) ** 1.6;
  return raw + (nearest - raw) * pull;
}

function dragAnimSlider(clientX) {
  animRaw = animRawFromX(clientX);
  setAnimSliderPos(Math.round(animMagneticPos(animRaw)) + 1);
  setAnimSliderMarks(Math.round(animRaw) + 1);
}

function endAnimDrag(cancelled) {
  if (!animDragging) return;
  animDragging = false;
  animRoot.classList.remove('dragging');
  try {
    animTrack.releasePointerCapture(animPointerId);
  } catch {}
  animPointerId = null;
  if (cancelled) renderAnimations();
  else commitAnimationsLevel(Math.round(animRaw) + 1);
}

function setupAnimationsControls() {
  animTrack.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    animTrack.focus({ preventScroll: true });
    try {
      animTrack.setPointerCapture(e.pointerId);
    } catch {}
    animDragging = true;
    animPointerId = e.pointerId;
    animRoot.classList.add('dragging');
    dragAnimSlider(e.clientX);
  });
  window.addEventListener('pointermove', (e) => {
    if (animDragging && e.pointerId === animPointerId) dragAnimSlider(e.clientX);
  });
  window.addEventListener('pointerup', (e) => {
    if (!animDragging || e.pointerId !== animPointerId) return;
    dragAnimSlider(e.clientX);
    endAnimDrag(false);
  });
  window.addEventListener('pointercancel', (e) => {
    if (animDragging && e.pointerId === animPointerId) endAnimDrag(true);
  });
  animTrack.addEventListener('keydown', (e) => {
    let next = state.animationsLevel + 1;
    if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next += 1;
    else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next -= 1;
    else if (e.key === 'Home') next = 1;
    else if (e.key === 'End') next = 4;
    else return;
    e.preventDefault();
    commitAnimationsLevel(next);
  });
  const toggles = [
    [animGeometryToggle, 'animationsGeometry'],
    [animStreamToggle, 'animationsStream'],
    [animControlsToggle, 'animationsControls'],
    [animEffectsToggle, 'animationsEffects'],
  ];
  toggles.forEach(([input, key]) => {
    input.addEventListener('change', () => {
      state[key] = input.checked;
      saveAnimations();
    });
  });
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

function setCtxSliderPos(pos) {
  const pct = (Math.min(2, Math.max(0, pos)) / 2) * 100;
  ctxThumb.style.left = `${pct}%`;
  ctxFill.style.width = `${pct}%`;
}

function setCtxSliderMarks(level) {
  const ui = level + 1;
  ctxDots.forEach((dot) => {
    const l = Number(dot.dataset.level);
    dot.classList.toggle('on', l <= ui);
    dot.classList.toggle('current', l === ui);
  });
  ctxLabels.forEach((label) => {
    const l = Number(label.dataset.level);
    label.classList.toggle('on', l <= ui);
    label.classList.toggle('current', l === ui);
  });
}

function renderAutoContextPreview() {
  const on = {
    screenshot: state.autoContextScreenshot !== false,
    selection: state.autoContextSelection !== false,
    window: state.autoContextWindow !== false,
  };
  contextPreviewChips.forEach((chip) => {
    chip.classList.toggle('off', !on[chip.dataset.ctxPart]);
  });
}

function renderAutoContextLevel() {
  const level = Math.min(2, Math.max(0, Math.round(Number(state.autoContextLevel) || 0)));
  state.autoContextLevel = level;
  const info = AUTO_CONTEXT_LEVELS[level];
  const name = t(info.nameKey);
  ctxLevel.textContent = t('settings.auto_context.level', { level: level + 1 });
  ctxName.textContent = name;
  ctxDesc.textContent = t(info.descKey);
  ctxTrack.setAttribute('aria-valuenow', String(level + 1));
  ctxTrack.setAttribute('aria-valuetext', t('settings.auto_context.valuetext', { level: level + 1, name }));
  setCtxSliderMarks(level);
  if (!ctxDragging) setCtxSliderPos(level);
  renderAutoContextPreview();
}

function commitAutoContextLevel(level) {
  const next = Math.min(2, Math.max(0, Math.round(level)));
  const changed = next !== state.autoContextLevel;
  state.autoContextLevel = next;
  renderAutoContextLevel();
  if (changed) {
    invoke('set_auto_context_level', { level: next }).catch((err) =>
      console.error('Не удалось сохранить уровень контекста:', err),
    );
  }
}

function renderAutoContextTypes() {
  ctxTypeScreenshot.checked = state.autoContextScreenshot !== false;
  ctxTypeSelection.checked = state.autoContextSelection !== false;
  ctxTypeWindow.checked = state.autoContextWindow !== false;
  renderAutoContextPreview();
}

function saveAutoContextTypes() {
  invoke('set_auto_context_types', {
    screenshotEnabled: state.autoContextScreenshot,
    selectionEnabled: state.autoContextSelection,
    windowEnabled: state.autoContextWindow,
  }).catch((err) => console.error('Не удалось сохранить типы контекста:', err));
}

function renderAutoContextScreen() {
  const screens = ['primary', 'active', 'cursor', 'custom'];
  const screen = screens.includes(state.autoContextScreen) ? state.autoContextScreen : 'primary';
  state.autoContextScreen = screen;
  ctxScreenRadios.forEach((radio) => {
    radio.checked = radio.value === screen;
  });
  ctxMonitorField.hidden = screen !== 'custom';
  ctxMonitorSelect.replaceChildren();
  monitors.forEach((monitor, index) => {
    const option = document.createElement('option');
    option.value = monitor.id;
    option.textContent =
      t('settings.monitor.option', {
        n: index + 1,
        w: monitor.width,
        h: monitor.height,
      }) + (monitor.primary ? t('settings.monitor.primary') : '');
    ctxMonitorSelect.append(option);
  });
  if (!monitors.some((monitor) => monitor.id === state.autoContextMonitor) && monitors.length) {
    state.autoContextMonitor = monitors[0].id;
  }
  ctxMonitorSelect.value = state.autoContextMonitor;
}

function saveAutoContextScreen() {
  invoke('set_auto_context_screen', {
    screen: state.autoContextScreen,
    monitor: state.autoContextMonitor,
  }).catch((err) => console.error('Не удалось сохранить экран контекста:', err));
}

function ctxRawFromX(clientX) {
  const rect = ctxTrack.getBoundingClientRect();
  const t = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
  return t * 2;
}

function ctxMagneticPos(raw) {
  const nearest = Math.round(raw);
  const dist = Math.abs(raw - nearest);
  if (dist >= 0.5) return raw;
  const pull = (1 - dist / 0.5) ** 1.6;
  return raw + (nearest - raw) * pull;
}

function dragCtxSlider(clientX) {
  ctxRaw = ctxRawFromX(clientX);
  setCtxSliderPos(ctxMagneticPos(ctxRaw));
  setCtxSliderMarks(Math.round(ctxRaw));
}

function endCtxDrag(cancelled) {
  if (!ctxDragging) return;
  ctxDragging = false;
  ctxRoot.classList.remove('dragging');
  try {
    ctxTrack.releasePointerCapture(ctxPointerId);
  } catch {}
  ctxPointerId = null;
  if (cancelled) renderAutoContextLevel();
  else commitAutoContextLevel(Math.round(ctxRaw));
}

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
  dragCtxSlider(e.clientX);
});
window.addEventListener('pointermove', (e) => {
  if (ctxDragging && e.pointerId === ctxPointerId) dragCtxSlider(e.clientX);
});
window.addEventListener('pointerup', (e) => {
  if (!ctxDragging || e.pointerId !== ctxPointerId) return;
  dragCtxSlider(e.clientX);
  endCtxDrag(false);
});
window.addEventListener('pointercancel', (e) => {
  if (ctxDragging && e.pointerId === ctxPointerId) endCtxDrag(true);
});
ctxTrack.addEventListener('keydown', (e) => {
  let next = state.autoContextLevel;
  if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next += 1;
  else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next -= 1;
  else if (e.key === 'Home') next = 0;
  else if (e.key === 'End') next = 2;
  else return;
  e.preventDefault();
  commitAutoContextLevel(next);
});

function showCtxListError(message) {
  ctxListError.hidden = !message;
  ctxListError.textContent = message || '';
}

function showCtxPickerError(message) {
  ctxPickerError.hidden = !message;
  ctxPickerError.textContent = message || '';
}

function applyContextLists(lists) {
  if (!lists || typeof lists !== 'object') return;
  state.autoContextWhitelist = Array.isArray(lists.whitelist) ? lists.whitelist : [];
  state.autoContextBlacklist = Array.isArray(lists.blacklist) ? lists.blacklist : [];
  renderContextLists();
}

function renderContextList(kind, entries, listEl, emptyEl) {
  const list = Array.isArray(entries) ? entries : [];
  listEl.replaceChildren();
  emptyEl.hidden = list.length > 0;
  list.forEach((app) => {
    const row = document.createElement('div');
    row.className = 'context-app-row';
    const info = document.createElement('div');
    info.className = 'context-app-info';
    const name = document.createElement('span');
    name.className = 'context-app-name';
    name.textContent = app.name || app.exe;
    const meta = document.createElement('span');
    meta.className = 'context-app-meta';
    meta.textContent = app.path ? `${app.exe} — ${app.path}` : app.exe;
    info.append(name, meta);
    const remove = document.createElement('button');
    remove.type = 'button';
    remove.className = 'context-app-remove';
    remove.textContent = '×';
    const label = t('settings.auto_context.remove_app');
    remove.title = label;
    remove.setAttribute('aria-label', `${label}: ${app.name || app.exe}`);
    remove.addEventListener('click', () => removeContextApp(kind, app));
    row.append(info, remove);
    listEl.append(row);
  });
}

function renderContextLists() {
  renderContextList('white', state.autoContextWhitelist, ctxWhiteList, ctxWhiteEmpty);
  renderContextList('black', state.autoContextBlacklist, ctxBlackList, ctxBlackEmpty);
}

async function removeContextApp(kind, app) {
  showCtxListError('');
  try {
    const lists = await invoke('remove_context_app', { list: kind, exe: app.exe });
    applyContextLists(lists);
    if (!contextPicker.hidden) {
      if (contextPickerTab === 'windows') renderContextCandidates('windows');
      else if (contextPickerTab === 'apps') renderContextCandidates('apps');
    }
  } catch (err) {
    showCtxListError(String(err));
  }
}

function renderContextCandidates(kind) {
  const isWindows = kind === 'windows';
  const listEl = isWindows ? ctxWindowsList : ctxAppsList;
  const statusEl = isWindows ? ctxWindowsStatus : ctxAppsStatus;
  const loading = isWindows ? contextWindowsLoading : contextAppsLoading;
  const data = isWindows ? contextWindows : contextApps;
  listEl.replaceChildren();
  if (loading) {
    statusEl.hidden = false;
    statusEl.textContent = t('settings.auto_context.loading');
    return;
  }
  if (!data) {
    statusEl.hidden = true;
    statusEl.textContent = '';
    return;
  }
  if (!data.length) {
    statusEl.hidden = false;
    statusEl.textContent = t('settings.auto_context.no_apps');
    return;
  }
  const query = isWindows ? '' : contextAppsQuery.trim().toLowerCase();
  const tokens = query.split(/\s+/).filter(Boolean);
  const items = isWindows
    ? data
    : data.filter((candidate) => {
        const haystack = [candidate.name, candidate.exe, candidate.path, candidate.detail]
          .join(' ')
          .toLowerCase();
        return tokens.every((token) => haystack.includes(token));
      });
  if (!items.length) {
    statusEl.hidden = false;
    statusEl.textContent = t('settings.auto_context.no_results');
    return;
  }
  statusEl.hidden = true;
  statusEl.textContent = '';
  const entries =
    contextPickerList === 'white' ? state.autoContextWhitelist : state.autoContextBlacklist;
  const current = new Set(entries.map((item) => String(item.exe || '').toLowerCase()));
  items.forEach((candidate) => {
    const exe = String(candidate?.exe || '');
    if (!exe) return;
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'ctx-candidate';
    const primary = document.createElement('span');
    primary.className = 'ctx-candidate-name';
    const secondary = document.createElement('span');
    secondary.className = 'ctx-candidate-meta';
    if (isWindows) {
      primary.textContent = candidate.detail || candidate.name || exe;
      secondary.textContent = candidate.path
        ? `${candidate.name || exe} — ${candidate.path}`
        : candidate.name || exe;
    } else {
      primary.textContent = candidate.name || exe;
      secondary.textContent = candidate.detail || candidate.path || exe;
    }
    btn.append(primary, secondary);
    const already = current.has(exe.toLowerCase());
    btn.disabled = already;
    if (already) btn.title = t('settings.auto_context.already_added');
    btn.addEventListener('click', () =>
      submitContextApp({ exe, name: candidate.name || exe, path: candidate.path || '' }),
    );
    listEl.append(btn);
  });
}

async function loadContextWindows() {
  if (contextWindowsLoading) return;
  contextWindowsLoading = true;
  renderContextCandidates('windows');
  try {
    const result = await invoke('list_context_windows');
    contextWindows = Array.isArray(result) ? result : [];
  } catch (err) {
    contextWindows = [];
    showCtxPickerError(String(err));
  }
  contextWindowsLoading = false;
  if (contextPickerTab === 'windows') renderContextCandidates('windows');
}

async function loadContextApps() {
  if (contextAppsLoading) return;
  contextAppsLoading = true;
  renderContextCandidates('apps');
  try {
    const result = await invoke('list_context_apps');
    contextApps = Array.isArray(result) ? result : [];
  } catch (err) {
    contextApps = [];
    showCtxPickerError(String(err));
  }
  contextAppsLoading = false;
  if (contextPickerTab === 'apps') renderContextCandidates('apps');
}

function selectContextTab(tab) {
  contextPickerTab = ['windows', 'apps', 'manual'].includes(tab) ? tab : 'windows';
  ctxTabs.forEach((btn) => {
    const on = btn.dataset.ctxTab === contextPickerTab;
    btn.classList.toggle('active', on);
    btn.setAttribute('aria-selected', String(on));
  });
  ctxPanels.forEach((panel) => {
    panel.hidden = panel.dataset.ctxPanel !== contextPickerTab;
  });
  showCtxPickerError('');
  if (contextPickerTab === 'windows') {
    renderContextCandidates('windows');
    if (!contextWindows && !contextWindowsLoading) loadContextWindows();
  } else if (contextPickerTab === 'apps') {
    renderContextCandidates('apps');
    if (!contextApps && !contextAppsLoading) loadContextApps();
  } else {
    ctxManualPath.focus({ preventScroll: true });
  }
}

function openContextPicker(kind) {
  contextPickerList = kind === 'black' ? 'black' : 'white';
  ctxPickerTitle.textContent = t(
    contextPickerList === 'white'
      ? 'settings.auto_context.picker_title_white'
      : 'settings.auto_context.picker_title_black',
  );
  ctxPickerSubtitle.textContent = t(
    contextPickerList === 'white'
      ? 'settings.auto_context.whitelist_hint'
      : 'settings.auto_context.blacklist_hint',
  );
  showCtxPickerError('');
  ctxManualPath.value = '';
  contextAppsQuery = '';
  ctxAppsSearch.value = '';
  contextWindows = null;
  contextPicker.hidden = false;
  selectContextTab('windows');
}

function closeContextPicker() {
  contextPicker.hidden = true;
  showCtxPickerError('');
}

async function submitContextApp(payload) {
  showCtxPickerError('');
  try {
    const lists = await invoke('add_context_app', {
      list: contextPickerList,
      exe: payload.exe || '',
      name: payload.name || '',
      path: payload.path || '',
    });
    applyContextLists(lists);
    closeContextPicker();
  } catch (err) {
    showCtxPickerError(String(err));
  }
}

function setupContextControls() {
  ctxAddWhite.addEventListener('click', () => openContextPicker('white'));
  ctxAddBlack.addEventListener('click', () => openContextPicker('black'));
  ctxPickerCancel.addEventListener('click', closeContextPicker);
  contextPicker.addEventListener('click', (e) => {
    if (e.target === contextPicker) closeContextPicker();
  });
  ctxTabs.forEach((btn) => {
    btn.addEventListener('click', () => selectContextTab(btn.dataset.ctxTab));
  });
  ctxManualAdd.addEventListener('click', () => {
    submitContextApp({ exe: '', name: '', path: ctxManualPath.value.trim() });
  });
  ctxManualPath.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      submitContextApp({ exe: '', name: '', path: ctxManualPath.value.trim() });
    }
  });
  ctxManualBrowse.addEventListener('click', async () => {
    showCtxPickerError('');
    try {
      const path = await invoke('pick_context_executable');
      if (typeof path === 'string' && path) {
        ctxManualPath.value = path;
        ctxManualPath.focus({ preventScroll: true });
      }
    } catch (err) {
      showCtxPickerError(String(err));
    }
  });
  ctxAppsSearch.addEventListener('input', () => {
    contextAppsQuery = ctxAppsSearch.value;
    if (contextPickerTab === 'apps') renderContextCandidates('apps');
  });
  [ctxTypeScreenshot, ctxTypeSelection, ctxTypeWindow].forEach((toggle) => {
    toggle.addEventListener('change', () => {
      state.autoContextScreenshot = ctxTypeScreenshot.checked;
      state.autoContextSelection = ctxTypeSelection.checked;
      state.autoContextWindow = ctxTypeWindow.checked;
      renderAutoContextPreview();
      saveAutoContextTypes();
    });
  });
  ctxScreenRadios.forEach((radio) => {
    radio.addEventListener('change', () => {
      state.autoContextScreen = radio.value;
      if (state.autoContextScreen === 'custom' && !state.autoContextMonitor && monitors.length) {
        state.autoContextMonitor = monitors[0].id;
      }
      renderAutoContextScreen();
      saveAutoContextScreen();
    });
  });
  ctxMonitorSelect.addEventListener('change', () => {
    state.autoContextMonitor = ctxMonitorSelect.value;
    saveAutoContextScreen();
  });
  screenshotHotkeyToggle.addEventListener('change', () => {
    state.screenshotHotkeyEnabled = screenshotHotkeyToggle.checked;
    if (!state.screenshotHotkeyEnabled && recording && recordingTarget === 'screenshot') {
      cancelRecording();
    }
    renderHotkey();
    saveScreenshotHotkeys();
  });
  screenshotRegionHotkeyToggle.addEventListener('change', () => {
    state.screenshotRegionHotkeyEnabled = screenshotRegionHotkeyToggle.checked;
    if (!state.screenshotRegionHotkeyEnabled && recording && recordingTarget === 'screenshotRegion') {
      cancelRecording();
    }
    renderHotkey();
    saveScreenshotHotkeys();
  });
  voiceHotkeyToggle.addEventListener('change', async () => {
    if (!voiceHotkeyToggle.checked && recording && recordingTarget === 'voice') cancelRecording();
    try {
      state.voiceHotkeyEnabled = await invoke('set_voice_hotkey_enabled', {
        enabled: voiceHotkeyToggle.checked,
      });
    } catch (err) {
      console.error('Не удалось сохранить горячую клавишу голосового ввода:', err);
    }
    renderControls();
  });
  screenshotActionButtons.forEach((btn) => {
    btn.addEventListener('click', () => {
      const action = btn.dataset.action;
      if (!['add', 'replace', 'remove'].includes(action)) return;
      if (state.screenshotHotkeyAction === action) return;
      state.screenshotHotkeyAction = action;
      renderScreenshotAction();
      saveScreenshotHotkeys();
    });
  });
  [
    ['screenshot', screenshotHotkeyBtn],
    ['screenshotRegion', screenshotRegionHotkeyBtn],
    ['voice', voiceHotkeyBtn],
  ].forEach(([target, btn]) => {
    btn.addEventListener('click', () => {
      const field = HOTKEY_FIELDS[target];
      if (!field || !hotkeyFieldEnabled(field)) return;
      if (recording) cancelRecording();
      else startRecording(target);
    });
  });
}

function saveScreenshotHotkeys() {
  invoke('set_screenshot_hotkeys', {
    screenEnabled: state.screenshotHotkeyEnabled,
    regionEnabled: state.screenshotRegionHotkeyEnabled,
    action: state.screenshotHotkeyAction,
  }).catch((err) => console.error('Не удалось сохранить горячие клавиши скриншотов:', err));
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

async function startRecording(target = 'main') {
  if (recording) return;
  const field = HOTKEY_FIELDS[target];
  if (!field || !hotkeyFieldEnabled(field)) return;
  recording = true;
  recordingTarget = target;
  showHotkeyError('', target);
  field.btn.classList.add('recording');
  field.btn.setAttribute('aria-pressed', 'true');
  field.value.textContent = t('settings.hotkey.recording');
  suspendReady = invoke('suspend_hotkey').catch(() => {});
}

function cancelRecording() {
  if (!recording) return;
  recording = false;
  renderHotkeyField(recordingTarget);
  invoke('restore_hotkey').catch(() => {});
}

async function recordKey(e) {
  if (!recording) return;
  e.preventDefault();
  e.stopPropagation();
  e.stopImmediatePropagation();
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
  const target = recordingTarget;
  const field = HOTKEY_FIELDS[target];
  recording = false;
  field.value.textContent = t('settings.hotkey.saving');
  await suspendReady;
  try {
    if (target === 'screenshot' || target === 'screenshotRegion') {
      state[field.stateKey] = await invoke('set_screenshot_hotkey', {
        kind: field.kind,
        hotkey: combo,
      });
    } else {
      state[field.stateKey] = await invoke(field.command, { hotkey: combo });
    }
    renderHotkeyField(target);
  } catch (err) {
    renderHotkeyField(target);
    showHotkeyError(String(err), target);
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
    animateCategoryNext = btn.dataset.cat !== activeId;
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
  else startRecording('main');
});

function saveSystemPrompt() {
  clearTimeout(promptSaveTimer);
  promptSaveTimer = 0;
  systemPromptDirty = false;
  state.systemPrompt = systemPromptInput.value;
  systemPromptError.hidden = true;
  return invoke('set_system_prompt', { systemPrompt: state.systemPrompt }).catch((err) => {
    systemPromptError.textContent = String(err);
    systemPromptError.hidden = false;
  });
}

systemPromptInput.addEventListener('input', () => {
  state.systemPrompt = systemPromptInput.value;
  renderSystemPromptSummary();
  systemPromptDirty = true;
  clearTimeout(promptSaveTimer);
  promptSaveTimer = setTimeout(saveSystemPrompt, 500);
});

systemPromptInput.addEventListener('change', () => {
  if (systemPromptDirty) saveSystemPrompt();
});

window.addEventListener('blur', () => {
  if (recording) cancelRecording();
});

const settingsWindow = getCurrentWindow();

async function requestCloseSettings() {
  if (allowSettingsClose) {
    settingsWindow.close();
    return;
  }
  if (systemPromptDirty) await saveSystemPrompt();
  if (!(await resolveUnsavedTheme())) return;
  allowSettingsClose = true;
  settingsWindow.close();
}

if (typeof settingsWindow.onCloseRequested === 'function') {
  settingsWindow.onCloseRequested(async (event) => {
    if (allowSettingsClose || !themeDirty) return;
    event.preventDefault();
    if (await resolveUnsavedTheme()) {
      allowSettingsClose = true;
      settingsWindow.close();
    }
  });
}

document.getElementById('close').addEventListener('click', requestCloseSettings);

window.addEventListener('keydown', (e) => {
  if (recording) return;
  if (!contextPicker.hidden) {
    if (e.key === 'Escape') {
      e.preventDefault();
      closeContextPicker();
    }
    return;
  }
  if (!confirmModal.hidden) {
    if (e.key === 'Escape') {
      e.preventDefault();
      finishConfirm(false);
    }
    return;
  }
  if (!themeMenu.hidden) {
    if (e.key === 'Escape') {
      e.preventDefault();
      closeThemeMenu();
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
  if (e.key === 'Escape' && providerUi.addOpen) {
    e.preventDefault();
    providerUi.addOpen = false;
    addModelId.value = '';
    addModelAlias.value = '';
    renderCatalog();
    return;
  }
  if (e.key === 'Escape') {
    e.preventDefault();
    requestCloseSettings();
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
    const [settings, list, themeInfos, providerData] = await Promise.all([
      invoke('get_settings'),
      invoke('list_languages'),
      invoke('list_themes'),
      invoke('get_providers'),
    ]);
    if (providerData && Array.isArray(providerData.providers)) {
      providersState = providerData;
      providerUi.selectedId = providerData.active_provider;
    }
    state = {
      hotkey: settings.hotkey,
      voiceHotkey: settings.voice_hotkey || 'Ctrl+Shift+Space',
      systemPrompt: settings.system_prompt || '',
      screen: settings.screen,
      monitor: settings.monitor,
      position: settings.position,
      calculator: settings.calculator !== false,
      voiceInput: settings.voice_input !== false,
      voiceLanguage: settings.voice_language || '',
      closeProtection: Number(settings.close_protection) || 3,
      autoContextLevel: Math.min(2, Math.max(0, Number(settings.auto_context_level) || 0)),
      autoContextWhitelist: Array.isArray(settings.auto_context_whitelist)
        ? settings.auto_context_whitelist
        : [],
      autoContextBlacklist: Array.isArray(settings.auto_context_blacklist)
        ? settings.auto_context_blacklist
        : [],
      autoContextScreenshot: settings.auto_context_screenshot_enabled !== false,
      autoContextSelection: settings.auto_context_selection_enabled !== false,
      autoContextWindow: settings.auto_context_window_enabled !== false,
      autoContextScreen: settings.auto_context_screen || 'primary',
      autoContextMonitor: settings.auto_context_monitor || '',
      screenshotHotkeyEnabled: settings.screenshot_hotkey_enabled !== false,
      screenshotRegionHotkeyEnabled: settings.screenshot_region_hotkey_enabled !== false,
      screenshotHotkeyAction: ['add', 'replace', 'remove'].includes(settings.screenshot_hotkey_action)
        ? settings.screenshot_hotkey_action
        : 'add',
      screenshotHotkey: settings.screenshot_hotkey || 'Ctrl+S',
      screenshotRegionHotkey: settings.screenshot_region_hotkey || 'Ctrl+Shift+S',
      voiceHotkeyEnabled: settings.voice_hotkey_enabled !== false,
      uiLanguage: settings.ui_language || '',
      theme: settings.theme || 'builtin:dark',
      autostart: settings.autostart === true,
      animationsLevel: Number.isFinite(Number(settings.animations_level))
        ? Math.min(3, Math.max(0, Math.round(Number(settings.animations_level))))
        : 2,
      animationsGeometry: settings.animations_geometry !== false,
      animationsStream: settings.animations_stream !== false,
      animationsControls: settings.animations_controls !== false,
      animationsEffects: settings.animations_effects !== false,
    };
    languages = Array.isArray(list) ? list : [];
    themes = Array.isArray(themeInfos) ? themeInfos : [];
    if (state.voiceLanguage && !VOICE_LANGUAGES.some(([code]) => code === state.voiceLanguage)) {
      addVoiceLanguage(state.voiceLanguage, state.voiceLanguage, '');
    }
    if (settings.version) versionEl.textContent = `v${settings.version}`;
    showSettingsLoadError('');
  } catch (err) {
    console.error('Failed to load settings:', err);
    showSettingsLoadError(t('settings.load_error', { err: String(err) }));
  }
  try {
    monitors = await invoke('list_monitors');
  } catch (err) {
    console.error('Failed to load monitors:', err);
  }
  try {
    await Theme.load();
  } catch (err) {
    console.error('Failed to load theme:', err);
  }
  try {
    await Motion.load();
  } catch (err) {
    console.error('Failed to load animation settings:', err);
  }
  await reloadLanguage();
}

buildVoiceLanguages();
setupUiLanguageControls();
setupThemeControls();
setupContextControls();
setupAnimationsControls();
setupProviderControls();
if (settingsRetry) {
  settingsRetry.addEventListener('click', () => {
    showSettingsLoadError('');
    load();
  });
}
load();
