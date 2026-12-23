'use strict';

// Reproduction test for S11: "fix: allow globstars to match paths containing newlines"
const assert = require('assert');
const picomatch = require('../..');
const { isMatch } = picomatch;

describe('S11: globstars match paths containing newlines', () => {
  it('should match a newline inside a single segment with **', () => {
    assert(isMatch('a\nb', '**'));
    assert(isMatch('a\nb', '**', { dot: true }));
  });

  it('should match newlines across segments with **', () => {
    assert(isMatch('foo/a\nb/c', '**'));
    assert(isMatch('a\n/b\n', '**'));
  });

  it('should match newlines in segments consumed by a trailing globstar', () => {
    assert(isMatch('a/b\nc', 'a/**'));
    assert(isMatch('a/b\nc/d', 'a/**'));
  });

  it('should match newlines in segments consumed by a leading or inner globstar', () => {
    assert(isMatch('a\nb/c', '**/c'));
    assert(isMatch('a/x\ny/c', 'a/**/c'));
    assert(isMatch('a\nb/c.js', '**/*.js'));
    assert(isMatch('a/b\nc/d', 'a/**/*'));
  });

  it('should still respect dotfile rules for globstars', () => {
    assert(!isMatch('a\nb/.c', '**'));
    assert(!isMatch('.a\nb/c', '**/c'));
    assert(isMatch('.a\nb/c', '**/c', { dot: true }));
  });

  it('should still not let globstars match ".." segments with dot: true', () => {
    assert(!isMatch('a/../b\nc', 'a/**', { dot: true }));
  });
});
