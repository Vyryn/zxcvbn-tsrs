// Runs the zxcvbn-ts reference over the corpus and writes the parity fixtures.
// Run it with parity/generate.sh, from inside the zxcvbn-ts checkout.
import { writeFileSync, mkdirSync } from 'fs'
import { join } from 'path'
import { execSync } from 'child_process'
import { buildCorpus, Case } from './corpus'

const tsDir = process.cwd()
const outDir = join(__dirname, 'fixtures')

/* eslint-disable @typescript-eslint/no-var-requires */
const core = require(join(tsDir, 'packages/libraries/main/src/index.ts'))
const common = require(join(tsDir, 'packages/languages/common/src/index.ts'))
const en = require(join(tsDir, 'packages/languages/en/src/index.ts'))
const wordSequences = require(join(tsDir, 'packages/languages/en/src/wordSequences.json'))

const dictionary = { ...common.dictionary, ...en.dictionary }

interface Config {
  name: string
  options: Record<string, unknown>
  // which cases to run, by index in the corpus
  select: (index: number) => boolean
  // which cases also record every match of the matching step
  withMatches: (index: number) => boolean
}

const CONFIGS: Config[] = [
  {
    name: 'default',
    options: { dictionary, graphs: common.adjacencyGraphs },
    select: () => true,
    withMatches: (index) => index % 6 === 0,
  },
  {
    name: 'levenshtein',
    options: { dictionary, graphs: common.adjacencyGraphs, useLevenshteinDistance: true },
    select: () => true,
    withMatches: (index) => index % 24 === 0,
  },
  {
    name: 'custom',
    options: {
      dictionary: { ...dictionary, userInputs: ['acme', 'widgets', 'brian'] },
      graphs: { qwerty: common.adjacencyGraphs.qwerty, keypad: common.adjacencyGraphs.keypad },
      l33tTable: { a: ['4', '@'], e: ['3'], o: ['0', '()'], s: ['$', '5', 'z'], u: ['|_|', 'v'] },
      useLevenshteinDistance: true,
      levenshteinThreshold: 1,
      l33tMaxSubstitutions: 8,
      maxLength: 24,
      timeEstimationValues: {
        scoring: { 0: 1e4, 1: 1e7, 2: 1e9, 3: 1e11 },
        attackTime: {
          onlineThrottlingXPerHour: 200,
          onlineNoThrottlingXPerSecond: 50,
          offlineSlowHashingXPerSecond: 1e5,
          offlineFastHashingXPerSecond: 1e11,
        },
      },
    },
    select: (index) => index % 3 === 0,
    withMatches: (index) => index % 6 === 0,
  },
  {
    name: 'empty',
    options: {},
    select: (index) => index % 5 === 0,
    withMatches: () => false,
  },
]

// UTF-16 code unit index -> code point index, the indices of the Rust port
const charIndexMap = (password: string) => {
  const map: number[] = []
  let charIndex = 0
  for (const character of password) {
    for (let unit = 0; unit < character.length; unit += 1) {
      map.push(charIndex)
    }
    charIndex += 1
  }
  map.push(charIndex)
  return map
}

// JSON has no Infinity or NaN
const number = (value: number) => (Number.isFinite(value) ? value : String(value))

const SKIPPED_KEYS = new Set(['regexMatch', 'i', 'j'])

const serializeMatch = (match: Record<string, unknown>, map: number[]) => {
  const result: Record<string, unknown> = { i: map[match.i as number], j: map[match.j as number] }
  Object.keys(match)
    .sort()
    .forEach((key) => {
      if (SKIPPED_KEYS.has(key)) return
      const value = match[key]
      result[key] = typeof value === 'number' ? number(value) : value
    })
  return result
}

const runCase = (factory: any, { password, userInputs }: Case, withMatches: boolean) => {
  const result = factory.check(password, userInputs)
  const map = charIndexMap(result.password)
  const crackTimes: Record<string, unknown> = {}
  Object.keys(result.crackTimes).forEach((key) => {
    const { base, seconds, display } = result.crackTimes[key]
    crackTimes[key] = { base, seconds: number(seconds), display }
  })
  const entry: Record<string, unknown> = {
    password,
    userInputs: userInputs ?? [],
    checkedPassword: result.password,
    guesses: number(result.guesses),
    guessesLog10: number(result.guessesLog10),
    score: result.score,
    feedback: result.feedback,
    crackTimes,
    sequence: result.sequence.map((match: Record<string, unknown>) => serializeMatch(match, map)),
  }
  if (withMatches) {
    // the matching step on its own, in the order the matchers return them
    const userInputsOptions = factory.options.getUserInputsOptions(userInputs)
    const matches = factory.matching.match(result.password, userInputsOptions)
    entry.matches = matches.map((match: Record<string, unknown>) => serializeMatch(match, map))
  }
  return entry
}

const main = () => {
  mkdirSync(outDir, { recursive: true })
  const corpus = buildCorpus({
    passwords: common.dictionary['passwords-common'],
    words: [
      en.dictionary['commonWords-en'],
      en.dictionary['firstnames-en'],
      en.dictionary['lastnames-en'],
      en.dictionary['wikipedia-en'],
      common.dictionary['diceware-common'],
    ],
    wordSequences: Object.values(wordSequences),
    graphs: common.adjacencyGraphs,
  })
  CONFIGS.forEach((config) => {
    const factory = new core.ZxcvbnFactory(config.options)
    const lines: string[] = []
    corpus.forEach((testCase, index) => {
      if (config.select(index)) {
        lines.push(JSON.stringify(runCase(factory, testCase, config.withMatches(index))))
      }
    })
    writeFileSync(join(outDir, `${config.name}.jsonl`), `${lines.join('\n')}\n`)
    console.log(`${config.name}: ${lines.length} cases`)
  })
  const commit = execSync('git rev-parse HEAD', { cwd: tsDir }).toString().trim()
  const meta = {
    commit,
    // REFERENCE_YEAR of zxcvbn-ts is the year the fixtures were generated in
    referenceYear: new Date().getFullYear(),
    configs: CONFIGS.map(({ name, options }) => ({ name, options: describeOptions(options) })),
  }
  writeFileSync(join(outDir, 'meta.json'), `${JSON.stringify(meta, null, 2)}\n`)
}

// the options without the dictionary contents, which are the language data
const describeOptions = (options: Record<string, any>) => {
  const described: Record<string, unknown> = { ...options }
  if (options.dictionary) {
    described.dictionary = Object.fromEntries(
      Object.entries(options.dictionary).map(([name, words]: [string, any]) => [
        name,
        name === 'userInputs' ? words : `${words.length} words`,
      ]),
    )
  }
  if (options.graphs) {
    described.graphs = Object.keys(options.graphs)
  }
  return described
}

main()
