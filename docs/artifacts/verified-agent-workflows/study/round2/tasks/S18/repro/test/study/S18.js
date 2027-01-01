'use strict';

// AC1 for S18: "fix: scan full pattern when tokens are requested".
// When `scan()` is called with `{ tokens: true }` (and without `parts` or
// `scanToEnd`), the whole pattern must be scanned, so that every path
// segment of the input is reported as its own token, with the right flags,
// and `maxDepth` accounts for all of them.

const assert = require('assert');
const scan = require('../../lib/scan');

const values = result => result.tokens.map(t => t.value);
const globs = result => result.tokens.map(t => t.isGlob === true);

describe('S18: scan with { tokens: true } scans the full pattern', () => {
  it('returns one token per segment after the first glob segment', () => {
    const result = scan('foo/*/bar/baz.js', { tokens: true });
    assert.deepStrictEqual(values(result), ['foo', '*', 'bar', 'baz.js']);
    assert.deepStrictEqual(globs(result), [false, true, false, false]);
    assert.strictEqual(result.maxDepth, 4);
  });

  it('tokenizes every segment of a globstar pattern', () => {
    const result = scan('a/**/b/*.js', { tokens: true });
    assert.deepStrictEqual(values(result), ['a', '**', 'b', '*.js']);
    assert.deepStrictEqual(globs(result), [false, true, false, true]);
    assert.strictEqual(result.tokens[1].isGlobstar, true);
    assert.strictEqual(result.tokens[1].depth, Infinity);
    assert.strictEqual(result.maxDepth, Infinity);
  });

  it('tokenizes every segment after a brace segment', () => {
    const result = scan('foo/{a,b}/c/d', { tokens: true });
    assert.deepStrictEqual(values(result), ['foo', '{a,b}', 'c', 'd']);
    assert.deepStrictEqual(globs(result), [false, true, false, false]);
    assert.strictEqual(result.tokens[1].isBrace, true);
    assert.strictEqual(result.maxDepth, 4);
  });

  it('tokenizes every segment after a leading glob segment', () => {
    const result = scan('*/foo/bar', { tokens: true });
    assert.deepStrictEqual(values(result), ['*', 'foo', 'bar']);
    assert.deepStrictEqual(globs(result), [true, false, false]);
    assert.strictEqual(result.maxDepth, 3);
  });

  it('gives the same tokens as when parts are also requested', () => {
    const patterns = ['foo/*/bar/baz.js', 'a/**/b/*.js', 'foo/{a,b}/c/d', 'x/[ab]/y/z', '!./foo/*/bar'];
    for (const pattern of patterns) {
      const onlyTokens = scan(pattern, { tokens: true });
      const withParts = scan(pattern, { tokens: true, parts: true });
      assert.deepStrictEqual(onlyTokens.tokens, withParts.tokens, pattern);
      assert.strictEqual(onlyTokens.maxDepth, withParts.maxDepth, pattern);
    }
  });

  it('keeps tokens for patterns that were already fully scanned', () => {
    const result = scan('!./foo/*.js', { tokens: true });
    assert.deepStrictEqual(values(result), ['!./', 'foo', '*.js']);
    assert.strictEqual(result.tokens[0].isPrefix, true);
    assert.strictEqual(result.maxDepth, 2);
  });
});
