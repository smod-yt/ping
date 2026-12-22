const UI = (() => {
  let uid = 0;
  const selectStates = new WeakMap();

  // ---------- Custom tooltips (replaces native title tooltips) ----------

  let tooltipEl = null;
  let tipTarget = null;
  let tipPending = null;
  let tipTimer = 0;
  let tipMoveRaf = 0;
  let tipX = 0;
  let tipY = 0;
  let observing = false;
  let externalTipShown = false;
  const ownTitleRemovals = new WeakSet();

  // The main window capsule clips its own webview, so its tooltips live in a tiny
  // separate non-activating window positioned above the anchor.
  function usesExternalTooltip() {
    return Boolean(
      document.body &&
        document.body.classList.contains('main-page') &&
        window.__TAURI__ &&
        window.__TAURI__.core,
    );
  }

  function showExternalTooltip(target, text) {
    const rect = target.getBoundingClientRect();
    externalTipShown = true;
    window.__TAURI__.core
      .invoke('show_tooltip', {
        text,
        left: rect.left,
        top: rect.top,
        width: rect.width,
        height: rect.height,
      })
      .catch(() => {});
  }

  function hideExternalTooltip() {
    if (!externalTipShown) return;
    externalTipShown = false;
    window.__TAURI__.core.invoke('hide_tooltip').catch(() => {});
  }

  function ensureTooltip() {
    if (tooltipEl) return tooltipEl;
    tooltipEl = document.createElement('div');
    tooltipEl.className = 'ui-tooltip';
    tooltipEl.setAttribute('role', 'tooltip');
    tooltipEl.hidden = true;
    document.body.append(tooltipEl);
    return tooltipEl;
  }

  function positionTooltip(target) {
    if (!tooltipEl || !target) return;
    const rect = target.getBoundingClientRect();
    const tw = tooltipEl.offsetWidth;
    const th = tooltipEl.offsetHeight;
    const margin = 8;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    let left = rect.left + rect.width / 2 - tw / 2;
    left = Math.max(margin, Math.min(left, vw - tw - margin));
    let top = rect.top - th - 8;
    if (top < margin) top = rect.bottom + 8;
    if (top + th > vh - margin) top = Math.max(margin, vh - th - margin);
    tooltipEl.style.left = `${Math.round(left)}px`;
    tooltipEl.style.top = `${Math.round(top)}px`;
  }

  function showTooltip(target) {
    if (!target || !target.isConnected) return;
    const text = target.getAttribute('data-tooltip');
    if (!text) return;
    tipTarget = target;
    if (usesExternalTooltip()) {
      showExternalTooltip(target, text);
      return;
    }
    ensureTooltip();
    tooltipEl.textContent = text;
    tooltipEl.style.visibility = 'hidden';
    tooltipEl.hidden = false;
    positionTooltip(target);
    tooltipEl.style.visibility = '';
  }

  function hideTooltip() {
    clearTimeout(tipTimer);
    tipTimer = 0;
    tipPending = null;
    if (usesExternalTooltip()) {
      tipTarget = null;
      hideExternalTooltip();
      return;
    }
    if (!tooltipEl || tooltipEl.hidden) {
      tipTarget = null;
      return;
    }
    tipTarget = null;
    tooltipEl.hidden = true;
    tooltipEl.textContent = '';
  }

  function tooltipTargetAt(x, y) {
    if (typeof document.elementsFromPoint !== 'function') return null;
    const stack = document.elementsFromPoint(x, y);
    for (const node of stack) {
      if (!(node instanceof Element)) continue;
      const el = node.closest('[data-tooltip]');
      if (el && el.getAttribute('data-tooltip')) return el;
    }
    return null;
  }

  function updateHoverTarget() {
    const target = tooltipTargetAt(tipX, tipY);
    if (target === tipPending || target === tipTarget) return;
    clearTimeout(tipTimer);
    tipTimer = 0;
    if (tipTarget) hideTooltip();
    tipPending = target;
    if (!target) return;
    tipTimer = window.setTimeout(() => {
      tipTimer = 0;
      if (tipPending === target) showTooltip(target);
    }, 340);
  }

  document.addEventListener(
    'pointermove',
    (e) => {
      if (e.pointerType === 'touch') return;
      tipX = e.clientX;
      tipY = e.clientY;
      if (tipMoveRaf) return;
      tipMoveRaf = requestAnimationFrame(() => {
        tipMoveRaf = 0;
        updateHoverTarget();
      });
    },
    { passive: true },
  );

  document.addEventListener(
    'pointerdown',
    () => {
      hideTooltip();
    },
    true,
  );

  document.addEventListener(
    'focusin',
    (e) => {
      if (!(e.target instanceof Element)) return;
      const target = e.target.closest('[data-tooltip]');
      if (!target) return;
      const visible =
        target.matches(':focus-visible') || e.target.matches(':focus-visible');
      if (!visible) return;
      clearTimeout(tipTimer);
      tipPending = null;
      showTooltip(target);
    },
    true,
  );

  document.addEventListener(
    'focusout',
    (e) => {
      if (!tipTarget) return;
      const target = e.target instanceof Element ? e.target.closest('[data-tooltip]') : null;
      if (target === tipTarget) hideTooltip();
    },
    true,
  );

  window.addEventListener('scroll', hideTooltip, true);
  window.addEventListener('resize', hideTooltip);
  window.addEventListener('blur', hideTooltip);
  document.documentElement.addEventListener('mouseleave', hideTooltip);

  function migrateTitle(el) {
    if (!(el instanceof Element)) return;
    const text = el.getAttribute('title');
    if (text === null) return;
    if (text.trim()) el.setAttribute('data-tooltip', text);
    else el.removeAttribute('data-tooltip');
    if (observing) ownTitleRemovals.add(el);
    el.removeAttribute('title');
    if (tipTarget === el) {
      const nextText = el.getAttribute('data-tooltip');
      if (!nextText) {
        hideTooltip();
      } else if (usesExternalTooltip()) {
        showExternalTooltip(el, nextText);
      } else {
        ensureTooltip();
        tooltipEl.textContent = nextText;
        positionTooltip(el);
      }
    }
  }

  // ---------- Custom select dropdowns ----------

  let menuEl = null;
  let openState = null;
  let typeBuffer = '';
  let typeTime = 0;

  function findDescriptor(obj, prop) {
    let cur = obj;
    while (cur) {
      const desc = Object.getOwnPropertyDescriptor(cur, prop);
      if (desc) return desc;
      cur = Object.getPrototypeOf(cur);
    }
    return null;
  }

  function ensureMenu() {
    if (menuEl) return menuEl;
    menuEl = document.createElement('div');
    menuEl.className = 'ui-select-menu';
    menuEl.setAttribute('role', 'listbox');
    menuEl.hidden = true;
    menuEl.addEventListener('pointerdown', (e) => e.preventDefault());
    menuEl.addEventListener(
      'pointermove',
      (e) => {
        if (!openState) return;
        const btn = e.target instanceof Element ? e.target.closest('.ui-select-option') : null;
        if (!btn) return;
        const index = Number(btn.dataset.index);
        if (Number.isInteger(index) && index !== openState.highlight) {
          openState.highlight = index;
          updateActiveOption(openState, false);
        }
      },
      { passive: true },
    );
    menuEl.addEventListener('click', (e) => {
      if (!openState) return;
      const btn = e.target instanceof Element ? e.target.closest('.ui-select-option') : null;
      if (!btn) return;
      const index = Number(btn.dataset.index);
      const item = openState.items[index];
      if (item) selectOption(openState, item);
    });
    document.body.append(menuEl);
    return menuEl;
  }

  function closeState(state) {
    if (!state || !state.open) return;
    state.open = false;
    state.wrapper.classList.remove('open');
    state.trigger.setAttribute('aria-expanded', 'false');
    state.trigger.removeAttribute('aria-activedescendant');
    if (openState === state) {
      openState = null;
      if (menuEl) {
        menuEl.hidden = true;
        menuEl.replaceChildren();
      }
    }
  }

  function closeOpen() {
    if (openState) closeState(openState);
  }

  function renderMenu(state) {
    if (!menuEl || !state.open) return;
    const select = state.select;
    menuEl.replaceChildren();
    menuEl.id = state.listId;
    const items = [];
    const addOption = (option) => {
      const index = items.length;
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'ui-select-option';
      btn.setAttribute('role', 'option');
      btn.id = `${state.listId}-opt-${index}`;
      btn.dataset.index = String(index);
      btn.disabled = Boolean(option.disabled);
      const selected = option.index === select.selectedIndex;
      btn.setAttribute('aria-selected', String(selected));
      const text = document.createElement('span');
      text.className = 'ui-select-option-text';
      text.textContent = option.textContent.trim();
      btn.append(text);
      menuEl.append(btn);
      items.push({ option, el: btn, label: text.textContent });
    };
    for (const child of select.children) {
      if (child.tagName === 'OPTGROUP') {
        const label = (child.label || '').trim();
        if (label) {
          const head = document.createElement('div');
          head.className = 'ui-select-group';
          head.setAttribute('role', 'presentation');
          head.textContent = label;
          menuEl.append(head);
        }
        for (const opt of child.children) {
          if (opt.tagName === 'OPTION') addOption(opt);
        }
      } else if (child.tagName === 'OPTION') {
        addOption(child);
      }
    }
    state.items = items;
    const selectedIndex = items.findIndex((item) => item.option.index === select.selectedIndex);
    state.highlight = selectedIndex >= 0 ? selectedIndex : items.findIndex((item) => !item.option.disabled);
    updateActiveOption(state, false);
  }

  function updateActiveOption(state, scroll) {
    if (!menuEl || !state.open) return;
    menuEl.querySelectorAll('.ui-select-option.active').forEach((el) => el.classList.remove('active'));
    const item = state.items[state.highlight];
    if (!item) {
      state.trigger.removeAttribute('aria-activedescendant');
      return;
    }
    item.el.classList.add('active');
    state.trigger.setAttribute('aria-activedescendant', item.el.id);
    if (scroll) item.el.scrollIntoView({ block: 'nearest' });
  }

  function positionMenu(state) {
    if (!menuEl || !state.open) return;
    const rect = state.trigger.getBoundingClientRect();
    const margin = 8;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    let width = Math.max(rect.width, 160);
    width = Math.min(width, Math.max(1, vw - margin * 2));
    menuEl.style.width = `${Math.round(width)}px`;
    menuEl.style.maxHeight = 'none';
    const natural = menuEl.scrollHeight;
    const spaceBelow = vh - rect.bottom - 4 - margin;
    const spaceAbove = rect.top - 4 - margin;
    const openUp = spaceBelow < natural && spaceAbove > spaceBelow;
    const available = Math.max(40, openUp ? spaceAbove : spaceBelow);
    const maxHeight = Math.max(32, Math.min(natural, available));
    menuEl.style.maxHeight = `${Math.round(maxHeight)}px`;
    const height = Math.min(natural, maxHeight);
    let top = openUp ? rect.top - height - 4 : rect.bottom + 4;
    top = Math.max(margin, Math.min(top, vh - height - margin));
    let left = rect.left;
    left = Math.max(margin, Math.min(left, vw - width - margin));
    menuEl.style.left = `${Math.round(left)}px`;
    menuEl.style.top = `${Math.round(top)}px`;
    menuEl.style.transformOrigin = `center ${openUp ? 'bottom' : 'top'}`;
  }

  function openStateFor(state) {
    if (!state || state.select.disabled || !state.select.options.length) return;
    if (openState && openState !== state) closeState(openState);
    if (state.open) return;
    hideTooltip();
    ensureMenu();
    state.open = true;
    state.wrapper.classList.add('open');
    state.trigger.setAttribute('aria-expanded', 'true');
    state.trigger.setAttribute('aria-controls', state.listId);
    openState = state;
    renderMenu(state);
    menuEl.hidden = false;
    positionMenu(state);
    updateActiveOption(state, true);
  }

  function selectOption(state, item) {
    if (!item || item.option.disabled) return;
    const select = state.select;
    const prevIndex = select.selectedIndex;
    const prevValue = select.value;
    const trigger = state.trigger;
    closeState(state);
    try {
      trigger.focus({ preventScroll: true });
    } catch {}
    if (prevIndex === item.option.index && prevValue === item.option.value) {
      state.sync();
      return;
    }
    select.value = item.option.value;
    select.dispatchEvent(new Event('change', { bubbles: true }));
  }

  function moveHighlight(state, key) {
    const items = state.items;
    if (!items.length) return;
    let index;
    let step;
    if (key === 'Home') {
      index = -1;
      step = 1;
    } else if (key === 'End') {
      index = items.length;
      step = -1;
    } else {
      index = state.highlight;
      step = key === 'ArrowUp' ? -1 : 1;
    }
    for (let i = 0; i < items.length; i++) {
      index = (index + step + items.length) % items.length;
      if (!items[index].option.disabled) {
        state.highlight = index;
        break;
      }
    }
    updateActiveOption(state, true);
  }

  function typeahead(state, key) {
    const now = performance.now();
    if (now - typeTime > 600) typeBuffer = '';
    typeTime = now;
    typeBuffer += key.toLowerCase();
    const items = state.items;
    if (!items.length) return;
    for (let offset = 1; offset <= items.length; offset++) {
      const index = (Math.max(0, state.highlight) + offset - 1) % items.length;
      const item = items[index];
      if (!item || item.option.disabled) continue;
      if (item.label.toLowerCase().startsWith(typeBuffer)) {
        state.highlight = index;
        updateActiveOption(state, true);
        return;
      }
    }
  }

  document.addEventListener(
    'keydown',
    (e) => {
      if (!openState) return;
      const state = openState;
      const key = e.key;
      if (key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        closeState(state);
        try {
          state.trigger.focus({ preventScroll: true });
        } catch {}
        return;
      }
      if (key === 'Tab') {
        closeState(state);
        return;
      }
      if (key === 'Enter' || key === ' ') {
        e.preventDefault();
        e.stopPropagation();
        const item = state.items[state.highlight];
        if (item) selectOption(state, item);
        return;
      }
      if (key === 'ArrowDown' || key === 'ArrowUp' || key === 'Home' || key === 'End') {
        e.preventDefault();
        e.stopPropagation();
        moveHighlight(state, key);
        return;
      }
      if (key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
        e.preventDefault();
        e.stopPropagation();
        typeahead(state, key);
      }
    },
    true,
  );

  document.addEventListener(
    'pointerdown',
    (e) => {
      if (!openState) return;
      const target = e.target;
      if (
        openState.wrapper.contains(target) ||
        (openState.label && openState.label.contains(target)) ||
        (menuEl && menuEl.contains(target))
      ) {
        return;
      }
      closeState(openState);
    },
    true,
  );

  window.addEventListener(
    'scroll',
    (e) => {
      if (!openState) return;
      if (menuEl && e.target instanceof Node && menuEl.contains(e.target)) return;
      closeState(openState);
    },
    true,
  );
  window.addEventListener('resize', closeOpen);
  window.addEventListener('blur', closeOpen);

  function enhanceSelect(select) {
    if (!(select instanceof HTMLSelectElement)) return;
    if (selectStates.has(select)) return;
    if (select.dataset.uiSelect === 'native') return;

    const id = ++uid;
    const wrapper = document.createElement('div');
    wrapper.className = 'ui-select';
    const trigger = document.createElement('button');
    trigger.type = 'button';
    trigger.className = 'ui-select-trigger';
    trigger.setAttribute('role', 'combobox');
    trigger.setAttribute('aria-haspopup', 'listbox');
    trigger.setAttribute('aria-expanded', 'false');
    const valueEl = document.createElement('span');
    valueEl.className = 'ui-select-value';
    const chevron = document.createElement('span');
    chevron.className = 'ui-select-chevron';
    chevron.setAttribute('aria-hidden', 'true');
    chevron.innerHTML =
      '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6 6-6"/></svg>';
    trigger.append(valueEl, chevron);
    wrapper.append(trigger);

    select.dataset.uiSelect = 'native';
    select.classList.add('ui-select-native');
    select.setAttribute('aria-hidden', 'true');
    select.tabIndex = -1;
    select.inert = true;
    select.insertAdjacentElement('afterend', wrapper);

    const label = select.closest('label');
    const labelTextEl = label
      ? label.querySelector('.quick-field-label') ||
        label.querySelector(':scope > span:not(.quick-field-icon)')
      : null;
    if (labelTextEl) {
      if (!labelTextEl.id) labelTextEl.id = `ui-label-${id}`;
      trigger.setAttribute('aria-labelledby', labelTextEl.id);
    } else if (select.getAttribute('aria-label')) {
      trigger.setAttribute('aria-label', select.getAttribute('aria-label'));
    }
    const state = {
      select,
      wrapper,
      trigger,
      label,
      valueEl,
      listId: `ui-list-${id}`,
      open: false,
      items: [],
      highlight: -1,
      sync: null,
    };

    if (label) {
      const interactive = 'button, a, input, textarea, select, .ui-select, .ui-select-menu';
      label.addEventListener('mousedown', (e) => {
        if (!(e.target instanceof Element)) return;
        if (e.target.closest(interactive)) return;
        e.preventDefault();
      });
      label.addEventListener('click', (e) => {
        if (!(e.target instanceof Element)) return;
        if (e.target.closest(interactive)) return;
        e.preventDefault();
        if (trigger.disabled) return;
        try {
          trigger.focus({ preventScroll: true });
        } catch {}
        if (state.open) closeState(state);
        else openStateFor(state);
      });
    }

    state.sync = () => {
      if (!select.isConnected) {
        if (state.open) closeState(state);
        return;
      }
      const selected = select.options[select.selectedIndex] || null;
      const text = selected ? selected.textContent.trim() : '';
      if (valueEl.textContent !== text) valueEl.textContent = text;
      const disabled = Boolean(select.disabled);
      if (trigger.disabled !== disabled) trigger.disabled = disabled;
      if (wrapper.hidden !== Boolean(select.hidden)) wrapper.hidden = Boolean(select.hidden);
      const tip = select.getAttribute('data-tooltip') || select.getAttribute('title') || '';
      if (tip) trigger.setAttribute('data-tooltip', tip);
      else trigger.removeAttribute('data-tooltip');
      const aria = select.getAttribute('aria-label');
      if (aria && !trigger.hasAttribute('aria-labelledby')) trigger.setAttribute('aria-label', aria);
      if (state.open) {
        renderMenu(state);
        positionMenu(state);
      }
    };

    const valueDesc = findDescriptor(select, 'value');
    const indexDesc = findDescriptor(select, 'selectedIndex');
    const disabledDesc = findDescriptor(select, 'disabled');
    try {
      if (valueDesc && valueDesc.get && valueDesc.set) {
        Object.defineProperty(select, 'value', {
          configurable: true,
          get() {
            return valueDesc.get.call(this);
          },
          set(v) {
            valueDesc.set.call(this, v);
            state.sync();
          },
        });
      }
      if (indexDesc && indexDesc.get && indexDesc.set) {
        Object.defineProperty(select, 'selectedIndex', {
          configurable: true,
          get() {
            return indexDesc.get.call(this);
          },
          set(v) {
            indexDesc.set.call(this, v);
            state.sync();
          },
        });
      }
      if (disabledDesc && disabledDesc.get && disabledDesc.set) {
        Object.defineProperty(select, 'disabled', {
          configurable: true,
          get() {
            return disabledDesc.get.call(this);
          },
          set(v) {
            disabledDesc.set.call(this, v);
            state.sync();
          },
        });
      }
    } catch {}

    trigger.addEventListener('click', () => {
      if (state.open) closeState(state);
      else openStateFor(state);
    });
    trigger.addEventListener('keydown', (e) => {
      if (trigger.disabled) return;
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp' || e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        openStateFor(state);
      }
    });

    const observer = new MutationObserver(() => state.sync());
    observer.observe(select, {
      childList: true,
      subtree: true,
      characterData: true,
      attributes: true,
      attributeFilter: ['disabled', 'title', 'data-tooltip', 'aria-label', 'hidden'],
    });

    selectStates.set(select, state);
    state.sync();
  }

  function scanRoot(root) {
    if (!(root instanceof Element)) return;
    if (root.hasAttribute('title')) migrateTitle(root);
    root.querySelectorAll('[title]').forEach(migrateTitle);
    if (root instanceof HTMLSelectElement) enhanceSelect(root);
    root.querySelectorAll('select').forEach(enhanceSelect);
  }

  function init() {
    document.querySelectorAll('[title]').forEach(migrateTitle);
    document.querySelectorAll('select').forEach(enhanceSelect);
    const observer = new MutationObserver((records) => {
      const titleTargets = new Set();
      const added = [];
      for (const record of records) {
        if (record.type === 'attributes' && record.attributeName === 'title') {
          titleTargets.add(record.target);
        } else if (record.type === 'childList') {
          for (const node of record.addedNodes) {
            if (node.nodeType === 1) added.push(node);
          }
        }
      }
      for (const el of titleTargets) {
        if (ownTitleRemovals.has(el)) {
          ownTitleRemovals.delete(el);
          continue;
        }
        if (!(el instanceof Element) || !el.isConnected) continue;
        if (el.hasAttribute('title')) migrateTitle(el);
        else {
          el.removeAttribute('data-tooltip');
          if (tipTarget === el || tipPending === el) hideTooltip();
        }
      }
      for (const root of added) scanRoot(root);
      if (openState && !openState.select.isConnected) closeState(openState);
    });
    observer.observe(document.documentElement, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ['title'],
    });
    observing = true;
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
  else init();

  return {
    enhanceSelect,
    closeSelect: closeOpen,
  };
})();
