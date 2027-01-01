'use strict';

// S14: "fix: translate POSIX bracket negation by default"
// A leading `!` inside a bracket expression negates it (POSIX/bash), and this
// must hold without passing `{ posix: true }`.

const assert = require('assert');
const pm = require('../..');
const { isMatch } = pm;

describe('S14: POSIX bracket negation by default', () => {
  it('negates a plain bracket expression with a leading "!"', () => {
    assert(!isMatch('a', '[!a]'));
    assert(isMatch('b', '[!a]'));
    assert(!isMatch('b', '[!a-c]'));
    assert(isMatch('d', '[!a-c]'));
    assert(isMatch('x', '[!abc]'));
    assert(!isMatch('c', '[!abc]'));
  });

  it('negates inside a larger glob', () => {
    assert(isMatch('foo1.js', 'foo[!a-z].js'));
    assert(!isMatch('fooa.js', 'foo[!a-z].js'));
  });

  it('negates a bracket expression holding a POSIX class', () => {
    assert(!isMatch('a', '[![:alpha:]]'));
    assert(!isMatch('Z', '[![:alpha:]]'));
    assert(isMatch('9', '[![:alpha:]]'));
    assert(!isMatch('5', '[![:digit:]]'));
    assert(isMatch('b', '[![:digit:]]'));
  });

  it('behaves like the explicit { posix: true } option', () => {
    for (const [str, glob] of [['a', '[!a]'], ['b', '[!a]'], ['d', '[!a-c]'], ['a', '[![:alpha:]]'], ['9', '[![:alpha:]]']]) {
      assert.strictEqual(isMatch(str, glob), isMatch(str, glob, { posix: true }), `${str} vs ${glob}`);
    }
  });

  it('builds a negated character class by default', () => {
    assert(!pm.makeRe('[!a]').test('a'));
    assert(pm.makeRe('[!a]').test('b'));
  });
});
