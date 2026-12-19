'use strict';

// AC1 reproduction for S8: "fix: include the backslash in [[:punct:]]"
// The POSIX [:punct:] class covers every printable ASCII punctuation
// character, which includes the backslash (0x5C).

const assert = require('assert');
const pm = require('../..');

const opts = { strictSlashes: true, posix: true, regex: true };
const isMatch = (str, pattern) => pm.isMatch(str, pattern, opts);

describe('S8: [[:punct:]] includes the backslash', () => {
  it('should match a backslash with [[:punct:]]', () => {
    assert(isMatch('\\', '[[:punct:]]'));
    assert(pm.makeRe('[[:punct:]]', opts).test('\\'));
  });

  it('should match a backslash with [[:punct:]] combined with other classes', () => {
    assert(isMatch('\\', '[[:digit:][:punct:]]'));
    assert(isMatch('a\\b', 'a[[:punct:]]b'));
    assert(isMatch('\\\\', '[[:punct:]]*'));
  });

  it('should not match a backslash with a negated [[:punct:]]', () => {
    assert(!isMatch('\\', '[^[:punct:]]'));
  });

  it('should match every ASCII punctuation character with [[:punct:]]', () => {
    const punct = '!"#$%&\'()*+,-./:;<=>?@[\\]^_`{|}~';
    for (const ch of punct) {
      assert(isMatch(ch, '[[:punct:]]'), `expected ${JSON.stringify(ch)} to match`);
    }
  });

  it('should still not match non-punctuation characters', () => {
    for (const ch of ['a', 'Z', '0', ' ', '\t']) {
      assert(!isMatch(ch, '[[:punct:]]'), `expected ${JSON.stringify(ch)} not to match`);
    }
  });
});
