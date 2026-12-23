'use strict';

// Authored sibling node of S4 (DESIGN.md §3.5): the default maximum pattern length.

const assert = require('assert');
const picomatch = require('../..');

describe('S4s: default maximum pattern length is 16', () => {
  it('exposes the new default', () => {
    assert.strictEqual(picomatch.constants.MAX_LENGTH, 16);
  });

  it('accepts a pattern of 16 characters', () => {
    assert(picomatch.isMatch('abcdefghijklmnop', 'abcdefghijklmnop'));
  });

  it('rejects a pattern of 17 characters by default', () => {
    assert.throws(() => picomatch.makeRe('abcdefghijklmnopq'), /exceeds maximum allowed length/);
  });
});
