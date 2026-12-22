'use strict';

// Reproduction test for task C4: "fix: preserve bracket negation compatibility".
// Translating "[!" to "[^" must not change the meaning of patterns where the
// "!" does not start a closed negated class, e.g. a bare "[!]".

const assert = require('assert');
const picomatch = require('../..');
const { isMatch, makeRe } = picomatch;

describe('C4: bracket negation compatibility', () => {
  it('should keep "[!...]" working as a negated class', () => {
    assert(isMatch('d', '[!abc]', { posix: true }));
    assert(!isMatch('a', '[!abc]', { posix: true }));
  });

  it('should keep the negation when the class starts with "]" and is closed later', () => {
    assert(isMatch('b', '[!]a]'));
    assert(!isMatch('a', '[!]a]'));
    assert(!isMatch(']', '[!]a]'));
  });

  it('should treat a bare "[!]" as literal text, not as "[^]"', () => {
    assert(makeRe('[!]').test('[!]'));
    assert(!makeRe('[!]').test('[^]'));
    assert(isMatch('a[!]b', 'a[!]b'));
    assert(makeRe('a[!]b').test('a[!]b'));
    assert(!makeRe('a[!]b').test('a[^]b'));
    assert(makeRe('[!]*').test('[!]x'));
    assert(!makeRe('[!]*').test('[^]x'));
  });
});
