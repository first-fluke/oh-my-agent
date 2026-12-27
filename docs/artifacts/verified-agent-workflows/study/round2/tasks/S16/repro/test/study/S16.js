// S16 reproduction: fix(inc): fully capture prerelease identifier
// A prerelease identifier passed to inc() must be validated as a whole.
// Valid semver prerelease identifiers that start with digits (e.g. "1a",
// "2beta", "0abc", "1-a") must be accepted, not rejected because only a
// leading numeric part was captured.
const { test } = require('tap')
const inc = require('../../functions/inc')
const SemVer = require('../../classes/semver')

const cases = [
  // [version, release, identifier, identifierBase, options, expected]
  ['1.2.3', 'prerelease', '1a', undefined, {}, '1.2.4-1a.0'],
  ['1.2.3', 'prerelease', '2beta', undefined, {}, '1.2.4-2beta.0'],
  ['1.2.3', 'prerelease', '0abc', undefined, {}, '1.2.4-0abc.0'],
  ['1.2.3', 'prerelease', '1-a', undefined, {}, '1.2.4-1-a.0'],
  ['1.2.3', 'prerelease', 'abc.1a', undefined, {}, '1.2.4-abc.1a.0'],
  ['1.2.3', 'prerelease', 'beta.0x', undefined, {}, '1.2.4-beta.0x.0'],
  ['1.2.3', 'premajor', '1a', undefined, {}, '2.0.0-1a.0'],
  ['1.2.3', 'preminor', '1a', '1', {}, '1.3.0-1a.1'],
  ['1.2.3', 'prepatch', '1a', false, {}, '1.2.4-1a'],
  ['1.2.4-1a.0', 'prerelease', '1a', undefined, {}, '1.2.4-1a.1'],
  ['1.2.3', 'prerelease', '1a', undefined, { loose: true }, '1.2.4-1a.0'],
  ['1.2.3', 'prerelease', '2beta.3c', undefined, { loose: true }, '1.2.4-2beta.3c.0'],
]

test('inc() accepts full prerelease identifiers starting with digits', (t) => {
  for (const [v, release, id, base, opts, expected] of cases) {
    const label = `inc(${v}, ${release}, ${JSON.stringify(opts)}, ${id}, ${base})`
    t.equal(inc(v, release, opts, id, base), expected, label)
    const sv = new SemVer(v, opts)
    t.doesNotThrow(() => sv.inc(release, id, base), `SemVer#inc ${label}`)
    t.equal(sv.version, expected, `SemVer#inc ${label} version`)
  }
  t.end()
})

test('inc() still rejects invalid prerelease identifiers', (t) => {
  for (const id of ['01', '00', '1a..b', 'a$', '1a!', '1.']) {
    t.equal(inc('1.2.3', 'prerelease', id), null, `inc rejects ${id}`)
    t.throws(() => new SemVer('1.2.3').inc('prerelease', id), `SemVer#inc throws on ${id}`)
  }
  t.end()
})
