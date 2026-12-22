const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const root = path.join(__dirname, '..');

// Minimal JSONC reader matching the built-in files (comments + trailing commas).
function parseJsonc(raw) {
  let out = '';
  let quote = false;
  let escape = false;
  for (let i = 0; i < raw.length; i++) {
    const c = raw[i];
    const n = raw[i + 1];
    if (quote) {
      out += c;
      if (escape) escape = false;
      else if (c === '\\') escape = true;
      else if (c === '"') quote = false;
      continue;
    }
    if (c === '"') {
      quote = true;
      out += c;
      continue;
    }
    if (c === '/' && n === '/') {
      while (i < raw.length && raw[i] !== '\n') i++;
      continue;
    }
    if (c === '/' && n === '*') {
      i += 2;
      while (i < raw.length && !(raw[i] === '*' && raw[i + 1] === '/')) i++;
      i += 2;
      continue;
    }
    out += c;
  }
  return JSON.parse(out.replace(/,(\s*[}\]])/g, '$1'));
}

function flatten(value, prefix = '', out = {}) {
  for (const [key, item] of Object.entries(value)) {
    const full = prefix ? `${prefix}.${key}` : key;
    if (item && typeof item === 'object' && !Array.isArray(item)) flatten(item, full, out);
    else out[full] = item;
  }
  return out;
}

test('built-in locales have identical non-empty key sets', () => {
  const en = flatten(parseJsonc(fs.readFileSync(path.join(root, 'src/locales/en-US.json'), 'utf8')).strings);
  const ru = flatten(parseJsonc(fs.readFileSync(path.join(root, 'src/locales/ru-RU.json'), 'utf8')).strings);
  const enKeys = Object.keys(en).sort();
  const ruKeys = Object.keys(ru).sort();
  assert.deepEqual(enKeys, ruKeys);
  for (const key of enKeys) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof ru[key], 'string', `ru ${key}`);
    assert.ok(en[key].trim().length > 0, `empty en ${key}`);
    assert.ok(ru[key].trim().length > 0, `empty ru ${key}`);
  }
  for (const key of [
    'error.config_corrupt',
    'error.config_read',
    'error.config_save',
    'error.hotkey_unavailable',
    'error.system_prompt_long',
    'settings.load_error',
    'settings.retry',
  ]) {
    assert.ok(enKeys.includes(key), `missing ${key}`);
  }
});

test('all built-in themes define the same color keys', () => {
  const dir = path.join(root, 'src/themes');
  const files = fs.readdirSync(dir).filter((name) => name.endsWith('.json')).sort();
  assert.equal(files.length, 10);
  let expected = null;
  for (const file of files) {
    const theme = parseJsonc(fs.readFileSync(path.join(dir, file), 'utf8'));
    assert.ok(typeof theme.name === 'string' && theme.name.trim(), `${file} name`);
    const keys = Object.keys(theme.colors || {}).sort();
    assert.equal(keys.length, 16, `${file} color count`);
    if (expected) assert.deepEqual(keys, expected, file);
    else expected = keys;
  }
});
