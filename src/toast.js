const { listen } = window.__TAURI__.event;
const toast = document.getElementById('toast');
let currentKey = 'toast.close_confirm';

function renderToast() {
  toast.textContent = I18n.t(currentKey);
}

listen('toast:show', (event) => {
  currentKey = typeof event.payload === 'string' && event.payload ? event.payload : 'toast.close_confirm';
  renderToast();
  toast.classList.remove('show');
  void toast.offsetWidth;
  toast.classList.add('show');
});

listen('toast:hide', () => toast.classList.remove('show'));

async function refreshLanguage() {
  try {
    await I18n.load();
    I18n.apply();
  } catch {}
  renderToast();
}

async function refreshTheme() {
  try {
    await Theme.load();
  } catch {}
  try {
    await Motion.load();
  } catch {}
}

listen('ping:settings', () => {
  refreshLanguage();
  refreshTheme();
});
listen('ping:theme', (event) => {
  Theme.apply(event.payload);
});
refreshLanguage();
refreshTheme();
