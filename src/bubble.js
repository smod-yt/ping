const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

const shell = document.getElementById('bubble-shell');
const btn = document.getElementById('bubble-btn');
const closeBtn = document.getElementById('bubble-close');
let bubbleAnim = null;
let closeAnim = null;
let closeHoverSeq = 0;
let hoverActive = false;

function applyLanguage() {
  const label = I18n.t('bubble.expand');
  btn.title = label;
  btn.setAttribute('aria-label', label);
  const closeLabel = I18n.t('bubble.close');
  closeBtn.title = closeLabel;
  closeBtn.setAttribute('aria-label', closeLabel);
}

async function refreshSettings() {
  try {
    await Theme.load();
  } catch {}
  try {
    await Motion.load();
  } catch {}
  try {
    await I18n.load();
    I18n.apply();
    applyLanguage();
  } catch {}
}

function stopBubbleAnim() {
  if (!bubbleAnim) return;
  const anim = bubbleAnim;
  bubbleAnim = null;
  try {
    anim.cancel();
  } catch {}
}

function stopCloseAnim() {
  if (!closeAnim) return;
  const anim = closeAnim;
  closeAnim = null;
  try {
    anim.cancel();
  } catch {}
}

function closeHiddenTransform() {
  return document.body.dataset.dock === 'bottom'
    ? 'translateY(52px) scale(0.8)'
    : 'translateY(-52px) scale(0.8)';
}

function closeMotionAllowed() {
  return Motion.state.level > 0 && !Motion.reducedOS();
}

function showClose() {
  const seq = ++closeHoverSeq;
  stopCloseAnim();
  const wasOpen = closeBtn.classList.contains('open');
  const from = getComputedStyle(closeBtn);
  const start = wasOpen
    ? {
        transform: from.transform === 'none' ? 'translateY(0) scale(1)' : from.transform,
        opacity: from.opacity,
      }
    : { transform: closeHiddenTransform(), opacity: 0 };
  closeBtn.classList.add('open');
  closeBtn.tabIndex = 0;
  if (!closeMotionAllowed() || typeof closeBtn.animate !== 'function') return;
  const anim = closeBtn.animate(
    [start, { transform: 'translateY(0) scale(1)', opacity: 1 }],
    { duration: 180, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
  );
  closeAnim = anim;
  anim.onfinish = () => {
    if (closeAnim === anim) closeAnim = null;
    if (seq !== closeHoverSeq) return;
  };
}

function hideClose(immediate = false) {
  const seq = ++closeHoverSeq;
  stopCloseAnim();
  if (!closeBtn.classList.contains('open')) return;
  closeBtn.tabIndex = -1;
  const finish = () => {
    if (seq !== closeHoverSeq) return;
    closeBtn.classList.remove('open');
  };
  if (immediate || !closeMotionAllowed() || typeof closeBtn.animate !== 'function') {
    finish();
    return;
  }
  const from = getComputedStyle(closeBtn);
  const anim = closeBtn.animate(
    [
      {
        transform: from.transform === 'none' ? 'translateY(0) scale(1)' : from.transform,
        opacity: from.opacity,
      },
      { transform: closeHiddenTransform(), opacity: 0 },
    ],
    { duration: 140, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
  );
  closeAnim = anim;
  anim.onfinish = () => {
    if (closeAnim === anim) closeAnim = null;
    finish();
    try {
      anim.cancel();
    } catch {}
  };
}

function applyDock(bottom) {
  document.body.dataset.dock = bottom ? 'bottom' : 'top';
}

function enterHover() {
  if (hoverActive) return;
  hoverActive = true;
  invoke('set_bubble_hover', { on: true }).catch(() => {});
  showClose();
}

function leaveHover(immediate = false) {
  if (!hoverActive && !immediate) return;
  hoverActive = false;
  invoke('set_bubble_hover', { on: false }).catch(() => {});
  hideClose(immediate);
}

listen('ping:settings', refreshSettings).catch(() => {});

listen('ping:bubble_dock', (event) => {
  const payload = event && event.payload;
  applyDock(payload === true || (payload && payload.bottom === true));
});

listen('ping:bubble_in', () => {
  stopBubbleAnim();
  hoverActive = false;
  stopCloseAnim();
  hideClose(true);
  if (!Motion.allows('collapse', 1) || typeof btn.animate !== 'function') return;
  const minimal = Motion.state.level <= 1;
  const frames = minimal
    ? [{ opacity: 0 }, { opacity: 1 }]
    : [
        { opacity: 0, transform: 'scale(0.45)' },
        { opacity: 1, transform: 'scale(1)' },
      ];
  const anim = btn.animate(frames, {
    duration: minimal ? 120 : 160,
    easing: minimal ? 'ease' : 'cubic-bezier(0.22, 1, 0.36, 1)',
  });
  bubbleAnim = anim;
  anim.onfinish = () => {
    if (bubbleAnim === anim) bubbleAnim = null;
  };
});

listen('ping:bubble_out', () => {
  stopBubbleAnim();
  hoverActive = false;
  stopCloseAnim();
  hideClose(true);
  let ms = 0;
  if (Motion.allows('collapse', 1) && typeof btn.animate === 'function') {
    const minimal = Motion.state.level <= 1;
    ms = minimal ? 100 : 140;
    const frames = minimal
      ? [{ opacity: 1 }, { opacity: 0 }]
      : [
          { opacity: 1, transform: 'scale(1)' },
          { opacity: 0, transform: 'scale(0.35)' },
        ];
    const anim = btn.animate(frames, {
      duration: ms,
      easing: minimal ? 'ease' : 'cubic-bezier(0.4, 0, 0.2, 1)',
      fill: 'forwards',
    });
    bubbleAnim = anim;
  }
  setTimeout(() => {
    invoke('finish_expand').catch(() => {});
  }, ms);
});

shell.addEventListener('pointerenter', enterHover);
btn.addEventListener('pointerenter', enterHover);

shell.addEventListener('pointerleave', () => leaveHover());

closeBtn.addEventListener('click', (e) => {
  e.stopPropagation();
  leaveHover(true);
  invoke('close_bubble').catch(() => {});
});

let press = null;

btn.addEventListener('pointerdown', (e) => {
  if (e.button !== 0) return;
  e.preventDefault();
  leaveHover(true);
  const current = { x: e.clientX, y: e.clientY, handled: false, fallback: false, moved: false };
  press = current;
  // shortcut: Windows drag/click is polled in Rust; JS fallback covers other platforms.
  current.ready = invoke('bubble_press')
    .then((handled) => {
      current.handled = Boolean(handled);
      current.fallback = !current.handled;
    })
    .catch(() => {
      current.fallback = true;
    });
});

btn.addEventListener('pointermove', (e) => {
  if (!press || !press.fallback || press.moved) return;
  if (Math.hypot(e.clientX - press.x, e.clientY - press.y) <= 4) return;
  press.moved = true;
  getCurrentWindow().startDragging().catch(() => {});
});

window.addEventListener('pointerup', async () => {
  const current = press;
  press = null;
  if (!current) return;
  await current.ready;
  if (current.handled) return;
  if (current.moved) {
    invoke('bubble_snap').catch(() => {});
    return;
  }
  invoke('expand_bubble').catch(() => {});
});

invoke('get_bubble_dock')
  .then(applyDock)
  .catch(() => {});
refreshSettings();
