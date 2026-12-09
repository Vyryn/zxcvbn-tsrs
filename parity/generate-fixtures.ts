// Runs the zxcvbn-ts reference over the corpus and writes the parity fixtures.
// Run it with parity/generate.sh, from inside the zxcvbn-ts checkout.
import { writeFileSync, mkdirSync } from 'fs'
import { join } from 'path'
import { execSync } from 'child_process'
import { buildCorpus } from './corpus'
import { CONFIGS, common, core, en } from './configs'
import { runCase } from './run-case'

const tsDir = process.cwd()
const outDir = join(__dirname, 'fixtures')

const wordSequences = require(join(tsDir, 'packages/languages/en/src/wordSequences.json'))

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
