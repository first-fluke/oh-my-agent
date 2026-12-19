'use strict';

// S4 reproduction: `**` that is not alone in a path segment (i.e. it is
// adjacent to a literal) must behave exactly like a single `*`: it matches
// within one path segment and never crosses a path separator.

const assert = require('assert');
const picomatch = require('../..');
const { isMatch } = picomatch;

const single = pattern => pattern.replace(/\*\*/g, '*');

describe('S4: `**` adjacent to a literal is a single star', () => {
  describe('does not cross path separators', () => {
    it('leading `**` followed by an extension literal', () => {
      assert(!isMatch('a/b.js', '**.js'));
      assert(!isMatch('a/b/c.js', '**.js'));
      assert(!isMatch('a/b.md', '**.md'));
      assert(!isMatch('src/a/b.ts', '**.ts'));
    });

    it('leading `**` followed by a literal with options', () => {
      assert(!isMatch('a/b.js', '**.js', { dot: true }));
      assert(!isMatch('a/b.js', '**.js', { strictSlashes: true }));
      assert(!isMatch('a\\b.js', '**.js', { windows: true }));
      assert(!isMatch('a/b.js', '**.js', { windows: true }));
    });

    it('leading `./` prefix is stripped before the check', () => {
      assert(!isMatch('a/b.js', './**.js'));
    });

    it('compiled matchers and regexes agree', () => {
      assert.strictEqual(picomatch('**.js')('a/b.js'), false);
      assert.strictEqual(picomatch.makeRe('**.js').test('a/b.js'), false);
    });
  });

  describe('behaves like `*` within one segment', () => {
    it('still matches single-segment names', () => {
      assert(isMatch('b.js', '**.js'));
      assert(isMatch('.b.js', '**.js', { dot: true }));
      assert(!isMatch('.b.js', '**.js'));
      assert(!isMatch('b.txt', '**.js'));
      assert(isMatch('a/b.js', 'a/**.js'));
      assert(!isMatch('a/x/b.js', 'a/**.js'));
      assert(isMatch('a/xb', 'a/**b'));
      assert(!isMatch('a/x/b', 'a/**b'));
      assert(isMatch('ax/b', 'a**/b'));
      assert(!isMatch('a/x/b', 'a**/b'));
    });

    it('agrees with the single-star pattern on a fixture set', () => {
      const fixtures = ['b.js', '.b.js', 'a/b.js', 'a/b/c.js', 'a/.b.js', 'a.md', 'x/y.md', 'a/xb', 'a/x/b', 'ax/b', 'a/x/yb'];
      const patterns = ['**.js', '**.md', 'a/**.js', 'a/**b', 'a**/b', '**b'];
      for (const pattern of patterns) {
        for (const options of [{}, { dot: true }, { windows: true }]) {
          for (const fixture of fixtures) {
            assert.strictEqual(
              isMatch(fixture, pattern, options),
              isMatch(fixture, single(pattern), options),
              `${JSON.stringify(fixture)} vs ${pattern} ${JSON.stringify(options)}`
            );
          }
        }
      }
    });
  });

  describe('`**` alone in a segment is still a globstar', () => {
    it('matches across separators', () => {
      assert(isMatch('a/b.js', '**/*.js'));
      assert(isMatch('a/b/c.js', '**/*.js'));
      assert(isMatch('a/b/c', '**'));
      assert(isMatch('a/b/c.js', 'a/**/*.js'));
    });
  });
});
