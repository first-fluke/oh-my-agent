// Reproduction test for task C5:
//   fix(diff): fix prerelease to stable version diff logic (#755)
//
// When diffing a prerelease version against a higher stable (non-prerelease)
// version, the result must reflect the most significant part that actually
// changes between them. In particular, a change in the major number must be
// reported as 'major', and a change in the minor number (with the same
// major) must be reported as at least 'minor' - never a lower release type.
const { test } = require('tap')
const diff = require('../../functions/diff')

test('prerelease -> stable across a major change is major', (t) => {
  const cases = [
    ['1.1.1-pre', '2.1.1'],
    ['1.1.0-pre', '2.1.0'],
    ['1.0.1-pre', '2.0.1'],
    ['1.1.1-1', '2.0.0'],
    ['0.0.2-1', '1.0.2'],
    ['2.3.4-beta.1', '3.3.4'],
  ]
  for (const [low, high] of cases) {
    t.equal(diff(low, high), 'major', `diff(${low}, ${high}) === major`)
    t.equal(diff(high, low), 'major', `diff(${high}, ${low}) === major`)
  }
  t.end()
})

test('prerelease -> stable across a minor change (same major) is minor', (t) => {
  const cases = [
    ['1.0.1-pre', '1.1.1'],
    ['1.1.1-pre', '1.2.1'],
    ['0.1.1-1', '0.2.1'],
    ['2.3.4-beta.1', '2.4.4'],
  ]
  for (const [low, high] of cases) {
    t.equal(diff(low, high), 'minor', `diff(${low}, ${high}) === minor`)
    t.equal(diff(high, low), 'minor', `diff(${high}, ${low}) === minor`)
  }
  t.end()
})

test('prerelease -> its own stable release is unchanged', (t) => {
  const cases = [
    ['1.0.1-pre', '1.0.1', 'patch'],
    ['1.1.0-pre', '1.1.0', 'minor'],
    ['1.0.0-pre', '1.0.0', 'major'],
    ['1.1.1-pre', '1.1.1', 'patch'],
  ]
  for (const [low, high, wanted] of cases) {
    t.equal(diff(low, high), wanted, `diff(${low}, ${high}) === ${wanted}`)
    t.equal(diff(high, low), wanted, `diff(${high}, ${low}) === ${wanted}`)
  }
  t.end()
})
