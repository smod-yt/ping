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

listen('ping:settings', refreshLanguage);
refreshLanguage();
