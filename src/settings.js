const { getCurrentWindow } = window.__TAURI__.window;

const CATEGORIES = {
  window: {
    title: 'Окно и экран',
    description: 'Экран вызова окна и его положение на экране.',
    keywords: [
      'экран', 'монитор', 'дисплей', 'основной', 'активный', 'курсор', 'вручную', 'вызов',
      'положение', 'позиция', 'центр', 'выше', 'ниже', 'верхний', 'нижний', 'левый', 'правый', 'угол',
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

const buttons = [...document.querySelectorAll('.cat')];
const search = document.getElementById('search');
const catTitle = document.getElementById('cat-title');
const catDesc = document.getElementById('cat-desc');
const catEmpty = document.getElementById('cat-empty');

let activeId = 'window';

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
    catEmpty.hidden = false;
    catEmpty.textContent = EMPTY_TEXT;
  } else {
    catTitle.textContent = NOT_FOUND_TITLE;
    catDesc.textContent = NOT_FOUND_DESC;
    catEmpty.hidden = true;
  }
}

buttons.forEach((btn) => {
  btn.addEventListener('click', () => {
    activeId = btn.dataset.cat;
    render();
  });
});

search.addEventListener('input', render);

document.getElementById('close').addEventListener('click', () => getCurrentWindow().close());

window.addEventListener('keydown', (e) => {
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

render();
