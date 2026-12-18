const { listen } = window.__TAURI__.event;
const toast = document.getElementById('toast');

listen('toast:show', () => {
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
}

async function refreshTheme() {
  try {
    await Theme.load();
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
