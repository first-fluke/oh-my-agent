'use strict';

// Reproduction test for Q1T2:
//   "fix: handle terminal globstars in parenthesized patterns"
//
// A terminal globstar is a trailing `/**`. Outside parentheses, `a/**`
// matches `a` itself as well as anything below it. When the trailing `/**`
// ends a parenthesized pattern (it is followed by `)` and not by the end of
// the input), it must get the same handling: `(a/**)` must match what
// `a/**` matches. Today `(a/**)` does not match `a`.
//
// Left open on purpose: globstars followed by `|` inside a group,
// extglob groups such as `@(a/**)`, and dotfile handling.

const assert = require('assert');
const picomatch = require('../..');
const { isMatch } = picomatch;

describe('Q1T2: terminal globstars in parenthesized patterns', () => {
  it('a parenthesized terminal globstar matches the parent itself', () => {
    assert(isMatch('a', 'a/**'), 'sanity: a/** matches a');
    assert(isMatch('a', '(a/**)'));
    assert(isMatch('a/b', '(a/b/**)'));
    assert(isMatch('x/a', 'x/(a/**)'));
  });

  it('a parenthesized terminal globstar matches any depth', () => {
    assert(isMatch('a/b', '(a/**)'));
    assert(isMatch('a/b/c', '(a/**)'));
    assert(isMatch('a/b/c/d', '(a/**)'));
    assert(isMatch('a/b/c/d', '(a/b/**)'));
    assert(isMatch('x/a/b/c', 'x/(a/**)'));
  });

  it('(a/**) matches the same paths as a/**', () => {
    const fixtures = ['a', 'a/b', 'a/b/c', 'a/b/c/d', 'b', 'ab', 'b/a', 'x/a/b'];
    for (const fixture of fixtures) {
      assert.strictEqual(isMatch(fixture, '(a/**)'), isMatch(fixture, 'a/**'), fixture);
    }
  });

  it('does not match paths outside the pattern', () => {
    assert(!isMatch('b', '(a/**)'));
    assert(!isMatch('ab', '(a/**)'));
    assert(!isMatch('b/a', '(a/**)'));
    assert(!isMatch('x/a/b', '(a/**)'));
    assert(!isMatch('x', 'x/(a/**)'));
    assert(!isMatch('x/b', 'x/(a/**)'));
    assert(!isMatch('a', '(a/b/**)'));
  });
});
