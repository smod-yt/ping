const test = require('node:test');
const assert = require('node:assert/strict');
const {
  evaluateExpression,
  parseHeadersText,
  linkCitations,
  formatContextBlock,
  formatContextTooltip,
  screenshotHotkeyPlan,
} = require('../src/pure.js');

test('calculator evaluates arithmetic with precedence and unicode operators', () => {
  assert.equal(evaluateExpression('2+2'), '4');
  assert.equal(evaluateExpression('2 + 3 * 4'), '14');
  assert.equal(evaluateExpression('(2 + 3) * 4'), '20');
  assert.equal(evaluateExpression('2^3^2'), '512');
  assert.equal(evaluateExpression('2**3'), '8');
  assert.equal(evaluateExpression('-3 + 5'), '2');
  assert.equal(evaluateExpression('6×7'), '42');
  assert.equal(evaluateExpression('8÷2'), '4');
  assert.equal(evaluateExpression('5%2'), '1');
  assert.equal(evaluateExpression('1,5 * 2'), '3');
  assert.equal(evaluateExpression('1,5 / 2'), '0,75');
  assert.equal(evaluateExpression('.5 + .25'), '0.75');
});

test('calculator rejects invalid or non-finite expressions', () => {
  for (const bad of ['', 'abc', '1/0', '2+', '(1+2', '1 2', '2 */ 3', '2 + x']) {
    assert.equal(evaluateExpression(bad), null, bad);
  }
});

test('parseHeadersText parses valid header blocks and reports bad lines', () => {
  assert.deepEqual(parseHeadersText(''), { ok: true, value: {} });
  assert.deepEqual(parseHeadersText('X-Title: Ping\r\n\r\nHTTP-Referer: https://example.com\nX-Url: https://a.example/x:y'), {
    ok: true,
    value: {
      'X-Title': 'Ping',
      'HTTP-Referer': 'https://example.com',
      'X-Url': 'https://a.example/x:y',
    },
  });
  assert.deepEqual(parseHeadersText('no colon here'), { ok: false, line: 'no colon here' });
  assert.deepEqual(parseHeadersText(': empty-name'), { ok: false, line: ': empty-name' });
  assert.deepEqual(parseHeadersText('Bad Name: value'), { ok: false, line: 'Bad Name: value' });
});

test('linkCitations rewrites source markers and skips code/images/existing links', () => {
  const sources = [
    { url: 'https://a.example/path(1)', title: 'A' },
    { url: 'https://b.example/x y', title: 'B' },
  ];
  const src = [
    'Fact [1] and [2], missing [9].',
    'Existing [1](https://keep.example) and ref [1]: https://keep.example',
    'Inline `[1]` stays, image ![1] stays.',
    '```',
    '[1] inside fence',
    '```',
  ].join('\n');
  const out = linkCitations(src, sources);
  assert.ok(out.includes('[1](https://a.example/path%281%29)'));
  assert.ok(out.includes('[2](https://b.example/x%20y)'));
  assert.ok(out.includes('missing [9]'));
  assert.ok(out.includes('[1](https://keep.example)'));
  assert.ok(out.includes('ref [1]: https://keep.example'));
  assert.ok(out.includes('`[1]` stays'));
  assert.ok(out.includes('![1] stays'));
  assert.ok(out.includes('```\n[1] inside fence\n```'));
  assert.equal(linkCitations('nothing [1]', []), 'nothing [1]');
  assert.equal(linkCitations('nothing [1]', null), 'nothing [1]');
});

test('formatContextBlock builds the context block and skips empty context', () => {
  const labels = {
    header: 'User context:',
    selected: 'Selected text: {text}',
    activeWindow: 'Active window:',
    windowTitle: '- Window title: {title}',
    processName: '- Process name: {name}',
  };
  assert.equal(formatContextBlock({}, labels), '');
  assert.equal(
    formatContextBlock(
      { selectedText: 'hello', windowTitle: 'Doc', processName: 'notepad.exe' },
      labels,
    ),
    [
      'User context:',
      'Selected text: hello',
      'Active window:',
      '- Window title: Doc',
      '- Process name: notepad.exe',
    ].join('\n'),
  );
  assert.equal(
    formatContextBlock({ windowTitle: '', processName: 'chrome.exe' }, labels),
    ['User context:', 'Active window:', '- Process name: chrome.exe'].join('\n'),
  );
});

test('formatContextTooltip shows context details and clips long text', () => {
  const labels = {
    selected: 'Selected text: {text}',
    selectedLabel: 'Selected text',
    activeWindow: 'Active window:',
    windowTitle: '- Window title: {title}',
    processName: '- Process name: {name}',
  };
  assert.equal(
    formatContextTooltip({ contextType: 'selected', text: '  hello\nworld  ' }, labels),
    'Selected text: hello world',
  );
  assert.equal(
    formatContextTooltip({ contextType: 'selected', text: 'abcde' }, labels, 4),
    'Selected text: abc…',
  );
  assert.equal(
    formatContextTooltip({ contextType: 'selected', text: 'abcde' }, labels, 5),
    'Selected text: abcde',
  );
  assert.equal(
    formatContextTooltip({ contextType: 'selected', text: '' }, labels),
    'Selected text',
  );
  assert.equal(
    formatContextTooltip(
      { contextType: 'window', windowTitle: 'Doc', processName: 'notepad.exe' },
      labels,
    ),
    ['Active window:', '- Window title: Doc', '- Process name: notepad.exe'].join('\n'),
  );
  assert.equal(
    formatContextTooltip({ contextType: 'window', processName: 'chrome.exe' }, labels),
    ['Active window:', '- Process name: chrome.exe'].join('\n'),
  );
});

test('screenshotHotkeyPlan implements add, replace and remove modes', () => {
  const none = [];
  const one = [{ kind: 'image', isScreenshot: true }];
  assert.deepEqual(screenshotHotkeyPlan(none, 'add'), { remove: false, add: true });
  assert.deepEqual(screenshotHotkeyPlan(one, 'add'), { remove: false, add: true });
  assert.deepEqual(screenshotHotkeyPlan(none, 'replace'), { remove: false, add: true });
  assert.deepEqual(screenshotHotkeyPlan(one, 'replace'), { remove: true, add: true });
  assert.deepEqual(screenshotHotkeyPlan(none, 'remove'), { remove: false, add: true });
  assert.deepEqual(screenshotHotkeyPlan(one, 'remove'), { remove: true, add: false });
});
