// Times zxcvbn-ts like compare/rust: `node bench.js <bundle> bench|cold`.
const fs = require('fs')
const [bundle, mode] = process.argv.slice(2)
const TYPICAL = 'r0sebudmaelstrom11/20/91aaaa'

if (mode === 'cold') {
  // loading the bundle (parsing its data), building the factory and the first check
  const start = process.hrtime.bigint()
  const zxcvbn = require(bundle).create()
  zxcvbn.check(TYPICAL)
  console.log((Number(process.hrtime.bigint() - start) / 1e6).toFixed(3))
  process.exit(0)
}

const zxcvbn = require(bundle).create()
const cases = fs
  .readFileSync(`${__dirname}/../../parity/fixtures/default.jsonl`, 'utf8')
  .split('\n')
  .filter(Boolean)
  .map((line) => JSON.parse(line))
  .map(({ password, userInputs }) => [password, userInputs])

const time = (runs, f) => {
  // warm up the JIT before measuring
  for (let i = 0; i < 3; i += 1) f()
  const times = []
  for (let i = 0; i < runs; i += 1) {
    const start = process.hrtime.bigint()
    f()
    times.push(Number(process.hrtime.bigint() - start) / 1e9)
  }
  times.sort((a, b) => a - b)
  return times[Math.floor(runs / 2)]
}

let sink = 0
const corpus = time(21, () => {
  for (const [password, userInputs] of cases) sink += zxcvbn.check(password, userInputs).score
})
const typical =
  time(21, () => {
    for (let i = 0; i < 1000; i += 1) sink += zxcvbn.check(TYPICAL).score
  }) / 1000
const long = '!'.repeat(256)
const longTime = time(21, () => {
  sink += zxcvbn.check(long).score
})
console.log(
  JSON.stringify({
    corpus_ms: +(corpus * 1e3).toFixed(2),
    typical_us: +(typical * 1e6).toFixed(2),
    long_ms: +(longTime * 1e3).toFixed(3),
    sink: sink > 0,
  }),
)
