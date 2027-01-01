'use strict';

// Reproduction test for Q1T3: "fix: return complete pattern parts from scan".
// For patterns with a leading slash, scan(pattern, { parts: true }).parts
// currently drops segments (e.g. '/a' -> []) or merges them across a slash
// (e.g. '/a/b' -> ['/a', 'b']). Every path segment of the pattern must be
// returned as its own part. Whether a leading empty part ('' before the
// leading slash) is included is left open.

const assert = require('assert');
const scan = require('../../lib/scan');

const segments = parts => parts.filter(p => p !== '');

function assertCompleteParts(pattern, expected) {
  const { parts } = scan(pattern, { parts: true });
  assert.ok(Array.isArray(parts), `parts should be an array for ${pattern}`);
  for (const part of parts) {
    assert.ok(!part.includes('/'), `part ${JSON.stringify(part)} of ${pattern} contains a slash`);
  }
  assert.deepStrictEqual(segments(parts), expected, `parts of ${pattern}`);
}

describe('Q1T3: scan returns complete pattern parts', () => {
  it('should return the segment after a single leading slash', () => {
    assertCompleteParts('/a', ['a']);
    assertCompleteParts('/foo', ['foo']);
    assertCompleteParts('/*', ['*']);
    assertCompleteParts('/*.js', ['*.js']);
  });

  it('should split every segment of absolute patterns', () => {
    assertCompleteParts('/a/b', ['a', 'b']);
    assertCompleteParts('/a/*.js', ['a', '*.js']);
    assertCompleteParts('/foo/bar/**/*.js', ['foo', 'bar', '**', '*.js']);
    assertCompleteParts('/a/b/', ['a', 'b']);
  });

  it('should keep returning parts of relative patterns', () => {
    assertCompleteParts('a/b', ['a', 'b']);
    assertCompleteParts('a/b/c/*', ['a', 'b', 'c', '*']);
    assertCompleteParts('./foo/@(bar)/**/*.js', ['foo', '@(bar)', '**', '*.js']);
  });
});
