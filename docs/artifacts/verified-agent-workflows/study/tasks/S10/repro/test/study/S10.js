'use strict'

// Reproduction test for S10:
// fix(cli): pass options to semver.valid() for loose version validation
// The CLI must honour -l/--loose when deciding which supplied versions are valid.

const t = require('tap')
const spawn = require('child_process').spawn
const bin = require.resolve('../../bin/semver')

const run = args => new Promise((resolve, reject) => {
  const c = spawn(process.execPath, [bin].concat(args))
  c.on('error', reject)
  const out = []
  const err = []
  c.stdout.setEncoding('utf-8')
  c.stdout.on('data', chunk => out.push(chunk))
  c.stderr.setEncoding('utf-8')
  c.stderr.on('data', chunk => err.push(chunk))
  c.on('close', (code, signal) => resolve({
    out: out.join(''), err: err.join(''), code, signal,
  }))
})

t.test('loose-only versions are accepted with --loose', async t => {
  for (const flag of ['-l', '--loose']) {
    const r1 = await run([flag, '1.2.3beta'])
    t.equal(r1.code, 0, `${flag} 1.2.3beta exits 0`)
    t.equal(r1.out, '1.2.3-beta\n', `${flag} 1.2.3beta prints cleaned version`)

    const r2 = await run([flag, '1.2.3-beta.01'])
    t.equal(r2.code, 0, `${flag} 1.2.3-beta.01 exits 0`)
    t.equal(r2.out, '1.2.3-beta.1\n', `${flag} 1.2.3-beta.01 prints cleaned version`)
  }
})

t.test('loose versions work with ranges and increments', async t => {
  const r1 = await run(['-l', '1.2.3beta', '-r', '1.2.3beta'])
  t.equal(r1.code, 0, 'loose version satisfies loose range')
  t.equal(r1.out, '1.2.3-beta\n')

  const r2 = await run(['--loose', '-i', 'minor', '1.2.3beta'])
  t.equal(r2.code, 0, 'loose version can be incremented')
  t.equal(r2.out, '1.3.0\n')
})

t.test('loose-only versions are still rejected without --loose', async t => {
  const r1 = await run(['1.2.3beta'])
  t.equal(r1.code, 1)
  t.equal(r1.out, '')
  const r2 = await run(['1.2.3-beta.01'])
  t.equal(r2.code, 1)
  t.equal(r2.out, '')
})

t.test('a loose-only version is kept next to a strictly valid one', async t => {
  // test/bin/semver.js runs the same arguments; its snapshot records the old output.
  const r = await run(['1.2.3foo', '1.2.3-bar', '-l'])
  t.equal(r.code, 0)
  t.equal(r.out, '1.2.3-bar\n1.2.3-foo\n')
})
