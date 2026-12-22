'use strict'

// Reproduction test for S2: "fix: handle prerelease bounds in subset"
//
// In the default (non-includePrerelease) mode, an exclusive upper bound with
// the lowest prerelease of a tuple, such as `<2.0.0-0` (what `^1.0.0`,
// `1.x` and `~1.2.0` desugar to), admits exactly the same versions as `<2.0.0`.
// So a range bounded by `<2.0.0` must be reported as a subset of one bounded
// by `<2.0.0-0`. With includePrerelease, `<2.0.0` also admits 2.0.0-0, so
// there it is NOT a subset.

const t = require('tap')
const subset = require('../../ranges/subset.js')

// sub, dom, expected, [options]
const cases = [
  // prerelease upper bound in the superset, default mode
  ['<2.0.0', '<2.0.0-0', true],
  ['>=1.0.0 <2.0.0', '^1.0.0', true],
  ['>=1.0.0 <2.0.0', '>=1.0.0 <2.0.0-0', true],
  ['>=1.0.0 <2.0.0', '1.x', true],
  ['>=1.2.0 <1.3.0', '~1.2.0', true],
  ['>=1.0.0 <2.0.0 || >=2.0.0 <3.0.0', '^1.0.0 || ^2.0.0', true],
  // any other prerelease of the same version draws the same line
  ['<2.0.0', '<2.0.0-alpha', true],
  ['>=1.0.0 <2.0.0', '>=1.0.0 <=2.0.0-rc.1', true],

  // with includePrerelease, <2.0.0 contains 2.0.0-0, which <2.0.0-0 excludes
  ['<2.0.0', '<2.0.0-0', false, { includePrerelease: true }],
  ['<2.0.0', '<2.0.0-alpha', false, { includePrerelease: true }],
  ['>=1.0.0 <2.0.0', '^1.0.0', false, { includePrerelease: true }],
  ['>=1.2.0 <1.3.0', '~1.2.0', false, { includePrerelease: true }],

  // a real prerelease in the subset still needs a matching tuple in the dom
  ['>=1.0.0 <2.0.0-beta', '^1.0.0', false],
  // ranges that genuinely exceed the bound stay non-subsets
  ['<=2.0.0', '<2.0.0-0', false],
  ['>=1.0.0 <2.0.1', '^1.0.0', false],
]

t.plan(cases.length)
for (const [sub, dom, expect, options = {}] of cases) {
  const msg = `${sub || "''"} ⊂ ${dom || "''"} = ${expect} ${JSON.stringify(options)}`
  t.equal(subset(sub, dom, options), expect, msg)
}
