'use strict'

// AC1 reproduction for S6: "fix: Warn when defaulting to --inc=patch in CLI".
// When -i/--inc/--increment is given without an explicit release level, the CLI
// still defaults to a patch increment, but must now emit a warning on stderr
// saying that it is defaulting to patch. An explicit level must not warn.

const t = require('tap')
const { spawnSync } = require('child_process')
const bin = require.resolve('../../bin/semver')

const run = args => {
  const r = spawnSync(process.execPath, [bin].concat(args), { encoding: 'utf8' })
  return { code: r.status, out: r.stdout, err: r.stderr }
}

for (const flag of ['-i', '--inc', '--increment']) {
  t.test(`${flag} without a level warns and defaults to patch`, async t => {
    const r = run([flag, '1.2.3'])
    t.equal(r.code, 0, 'exits successfully')
    t.equal(r.out.trim(), '1.2.4', 'still increments the patch level')
    t.notOk(/1\.2\.4/.test(r.err), 'result is not printed on stderr')
    t.match(r.err, /\S/, 'a warning is written to stderr')
    t.match(r.err, /patch/i, 'the warning mentions defaulting to patch')
  })
}

t.test('version before a bare --inc also warns', async t => {
  const r = run(['1.2.3', '--inc'])
  t.equal(r.code, 0)
  t.equal(r.out.trim(), '1.2.4')
  t.match(r.err, /patch/i, 'the warning mentions defaulting to patch')
})

t.test('explicit level does not warn', async t => {
  for (const level of ['patch', 'minor', 'major']) {
    const r = run(['-i', level, '1.2.3'])
    t.equal(r.code, 0)
    t.equal(r.err, '', `no warning for explicit ${level}`)
  }
  const r = run(['--inc=patch', '1.2.3'])
  t.equal(r.out.trim(), '1.2.4')
  t.equal(r.err, '', 'no warning for --inc=patch')
})
