'use strict'
// Reproduction for C3: "fix: prerelease identifier starting with digits".
// A prerelease identifier such as "1a" or "0abc" is a valid alphanumeric
// identifier that happens to start with digits. It must be captured whole,
// not truncated to its leading numeric part, wherever a prerelease is parsed
// without full-string anchoring (e.g. coerce with includePrerelease).
const { test } = require('tap')
const coerce = require('../../functions/coerce')
const parse = require('../../functions/parse')

test('coerce keeps prerelease identifiers that start with digits', (t) => {
  const cases = [
    ['1.2.3-0abc', '1.2.3-0abc'],
    ['1.2.3-1a', '1.2.3-1a'],
    ['1.2.3-1a.2', '1.2.3-1a.2'],
    ['1.2.3-123abc.4', '1.2.3-123abc.4'],
    ['v1.2.3-0a.b+build', '1.2.3-0a.b+build'],
    ['1.2.3-alpha.1a', '1.2.3-alpha.1a'],
    ['version 1.2.3-1a.2 here', '1.2.3-1a.2'],
  ]
  for (const [input, expected] of cases) {
    const c = coerce(input, { includePrerelease: true })
    t.ok(c, `coerce(${input}) is not null`)
    t.equal(c && c.version, expected.replace(/\+.*$/, ''), `coerce(${input}).version`)
    t.equal(c && c.raw, expected, `coerce(${input}).raw`)
    t.same(c && c.prerelease, parse(expected).prerelease, `coerce(${input}).prerelease`)
  }
  t.end()
})

test('rtl coerce keeps prerelease identifiers that start with digits', (t) => {
  const c = coerce('1.2.3-1a.2', { includePrerelease: true, rtl: true })
  t.equal(c && c.version, '1.2.3-1a.2')
  t.end()
})

test('parsing still treats such identifiers as one alphanumeric identifier', (t) => {
  t.same(parse('1.2.3-1a.2').prerelease, ['1a', 2])
  t.same(parse('1.2.3-0abc').prerelease, ['0abc'])
  t.end()
})
