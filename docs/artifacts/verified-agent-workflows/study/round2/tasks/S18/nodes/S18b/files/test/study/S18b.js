'use strict';

// The second task of S18, written by the study (DESIGN-2.md, section 3): `unescape` is on by default in scan().

const assert = require('assert');
const scan = require('../../lib/scan');

describe('S18b: scan() removes the backslashes before escaped characters by default', () => {
  it('removes them from the base', () => {
    assert.strictEqual(scan('path/\\*/a/*.js').base, 'path/*/a');
  });

  it('removes them from the glob', () => {
    assert.strictEqual(scan('a/*\\{b}.js').glob, '*{b}.js');
  });

  it('keeps them with unescape: false', () => {
    assert.strictEqual(scan('path/\\*/a/*.js', { unescape: false }).base, 'path/\\*/a');
    assert.strictEqual(scan('a/*\\{b}.js', { unescape: false }).glob, '*\\{b}.js');
  });
});
