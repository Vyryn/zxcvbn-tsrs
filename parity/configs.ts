// The option sets of the parity checks, shared by the fixtures and the stream.
import { join } from 'path'

/* eslint-disable @typescript-eslint/no-var-requires */
const tsDir = process.cwd()
export const core = require(join(tsDir, 'packages/libraries/main/src/index.ts'))
export const loadLanguage = (language: string) =>
  require(join(tsDir, 'packages/languages', language, 'src/index.ts'))
export const common = loadLanguage('common')
export const en = loadLanguage('en')

const dictionary = { ...common.dictionary, ...en.dictionary }

export interface Config {
  name: string
  options: Record<string, unknown>
  // which cases to run, by index in the corpus
  select: (index: number) => boolean
  // which cases also record every match of the matching step
  withMatches: (index: number) => boolean
}

export const CONFIGS: Config[] = [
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


// A language of its own: the common data, its dictionaries and translations, maybe with the
// Levenshtein option. "lang:de" or "lang-lev:de".
export const languageOptions = (config: string): Record<string, unknown> | undefined => {
  const match = config.match(/^lang(-lev)?:(.+)$/)
  if (!match) return undefined
  const language = loadLanguage(match[2])
  return {
    dictionary: { ...common.dictionary, ...language.dictionary },
    graphs: common.adjacencyGraphs,
    translations: language.translations,
    useLevenshteinDistance: Boolean(match[1]),
  }
}

export const optionsFor = (config: string): Record<string, unknown> => {
  const named = CONFIGS.find((c) => c.name === config)
  if (named) return named.options
  const language = languageOptions(config)
  if (language) return language
  throw new Error(`unknown config ${config}`)
}
