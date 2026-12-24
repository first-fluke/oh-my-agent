'use strict'

// Reproduction test for S2: "fix: handle prerelease bounds in subset"
//
// In the default (non-includePrerelease) mode, a range such as `^1.2.3-pre.1`
// admits the prereleases of 1.2.3 from pre.1 on, and then every release below
// 2.0.0. `^1.2.3-pre.0` admits all of these, too. So the first range must be
// reported as a subset of the second.

const t = require('tap')
const subset = require('../../ranges/subset.js')

// sub, dom, expected, [options]
const cases = [
  // the superset starts at the same or an earlier prerelease of the version
  ['^1.2.3-pre.1', '^1.2.3-pre.0', true],
  ['~1.2.3-pre.1', '~1.2.3-pre.0', true],
  ['~1.2.3-pre.1', '^1.2.3-pre.0', true],
  ['>=1.2.3-pre.0 <2.0.0-0', '^1.2.3-pre.0', true],
  ['>=1.2.3-pre.1 <2.0.0', '>=1.2.3-pre.0 <2.0.0', true],
  ['^1.2.3-pre.1', '^1.2.3-pre.0', true, { includePrerelease: true }],

  // the superset starts later
  ['^1.2.3-pre.0', '^1.2.3-pre.1', false],
  // the superset ends earlier
  ['^1.2.3-pre.1', '~1.2.3-pre.0', false],
  // the superset admits no prerelease of the version
  ['^1.2.3-pre.1', '^1.2.2', false],
]

t.plan(cases.length)
for (const [sub, dom, expect, options = {}] of cases) {
  const msg = `${sub || "''"} ⊂ ${dom || "''"} = ${expect} ${JSON.stringify(options)}`
  t.equal(subset(sub, dom, options), expect, msg)
}
