// Times a JavaScript zxcvbn like compare/rust: `node bench.js <ts|dropbox> <bundle> bench|cold|scores`.
// ts: the zxcvbn-ts bundle of lib.ts. dropbox: dist/zxcvbn.js of the original zxcvbn 4.4.2.
const fs = require('fs')
const [kind, bundle, mode] = process.argv.slice(2)
const TYPICAL = 'r0sebudmaelstrom11/20/91aaaa'

// a checker with zxcvbn-ts' interface: check(password, userInputs) -> { score, guessesLog10 }
const load = () => {
  if (kind === 'ts') return require(bundle).create()
  const zxcvbn = require(bundle)
  return {
    check: (password, userInputs) => {
      const result = zxcvbn(password, userInputs)
      return { score: result.score, guessesLog10: result.guesses_log10 }
    },
  }
}

if (mode === 'cold') {
  // loading the bundle (parsing its data), building the checker and the first check
  const start = process.hrtime.bigint()
  load().check(TYPICAL, [])
  console.log((Number(process.hrtime.bigint() - start) / 1e6).toFixed(3))
  process.exit(0)
}

const zxcvbn = load()
const fixtures = fs
  .readFileSync(`${__dirname}/../../parity/fixtures/default.jsonl`, 'utf8')
  .split('\n')
  .filter(Boolean)
  .map((line) => JSON.parse(line))

if (mode === 'scores') {
  // agreement with the zxcvbn-ts fixtures, and one line per password: password, score, log10
  let same = 0
  let higher = 0
  let lower = 0
  const lines = []
  for (const { password, userInputs, score } of fixtures) {
    const result = zxcvbn.check(password, userInputs)
    same += result.score === score
    higher += result.score > score
    lower += result.score < score
    lines.push(`${JSON.stringify(password)}\t${result.score}\t${result.guessesLog10.toFixed(2)}`)
  }
  console.log(`corpus ${fixtures.length}: same ${same}, higher ${higher}, lower ${lower}`)
  console.log(lines.join('\n'))
  process.exit(0)
}

const cases = fixtures.map(({ password, userInputs }) => [password, userInputs])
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
    for (let i = 0; i < 1000; i += 1) sink += zxcvbn.check(TYPICAL, []).score
  }) / 1000
const long = '!'.repeat(256)
const longTime = time(21, () => {
  sink += zxcvbn.check(long, []).score
})
console.log(
  JSON.stringify({
    corpus_ms: +(corpus * 1e3).toFixed(2),
    typical_us: +(typical * 1e6).toFixed(2),
    long_ms: +(longTime * 1e3).toFixed(3),
    sink: sink > 0,
  }),
)
