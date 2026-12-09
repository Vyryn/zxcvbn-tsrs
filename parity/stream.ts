// Streams zxcvbn-ts results as JSON lines for a large corpus, for the deep parity check: the
// Rust side (parity/src/bin/parity-check.rs) reads them from a pipe and checks each case, so
// nothing has to be stored. Run it with parity/deep.sh, from inside the zxcvbn-ts checkout.
//
//   node -r esbuild-register stream.ts <config> <corpus> [--shard i/n] [--matches-every n]
//
// config: default, levenshtein, custom, empty (the options of the fixtures), lang:<code> or
// lang-lev:<code> (the common data with one language, its translations, maybe Levenshtein).
//
// corpus:
//   fixtures                 the corpus of the fixtures
//   words:<code>             every word of every dictionary of a language, each once
//   mutations:<code>:<k>     k mutations of every word: case, l33t, reversal, years, ...
//   combos:<code>:<count>    words of the language joined into passphrases
//   user-inputs:<code>:<count> passwords made from user inputs, with the inputs
//   fuzz:<count>             random strings over many scripts, emoji and special characters
import {
  Case,
  DELIMITERS,
  buildCorpus,
  capitalize,
  createRandom,
  leet,
  mutate,
  pick,
  repeatsAndSequences,
} from './corpus'
import { core, common, en, loadLanguage, optionsFor } from './configs'
import { runCase } from './run-case'

const args = process.argv.slice(2)
const flag = (name: string) => {
  const index = args.indexOf(name)
  return index === -1 ? undefined : args[index + 1]
}
const [config, corpusSpec] = args
const [shard, shardCount] = (flag('--shard') ?? '0/1').split('/').map(Number)
const matchesEvery = Number(flag('--matches-every') ?? 0)

// a seed from a string, so every corpus is deterministic on its own
const seedOf = (text: string) => {
  let hash = 2166136261
  for (const c of text) {
    hash = Math.imul(hash ^ c.codePointAt(0)!, 16777619)
  }
  return hash >>> 0
}

// the words of a language, every dictionary, each word once, in dictionary order
const languageWords = (language: string): string[] => {
  const pack = loadLanguage(language)
  const seen = new Set<string>()
  const words: string[] = []
  Object.values(pack.dictionary as Record<string, unknown[]>).forEach((list) => {
    list.forEach((entry) => {
      const word = String(entry)
      if (!seen.has(word)) {
        seen.add(word)
        words.push(word)
      }
    })
  })
  return words
}

// more mutations than the fixtures: they are where the scoring of capitalization, l33t and
// reversal, and the matchers around a word, are exercised
const deepMutate = (random: () => number, word: string): string => {
  switch (Math.floor(random() * 16)) {
    case 0:
      return capitalize(word)
    case 1:
      return word.toUpperCase()
    case 2:
      return leet(random, word, 0.5)
    case 3:
      return leet(random, capitalize(word), 1)
    case 4:
      return Array.from(word).reverse().join('')
    case 5:
      return word + String(1900 + Math.floor(random() * 200))
    case 6:
      return word + pick(random, ['!', '1', '123', '?', '.', '@', '2024', '69'])
    case 7:
      return pick(random, ['1', '!', '#', 'my', 'the', '@']) + word
    case 8:
      return word + pick(random, DELIMITERS) + word
    case 9:
      // a typo, for the Levenshtein option
      return typo(random, word)
    case 10:
      return Array.from(word)
        .map((c) => (random() < 0.5 ? c.toUpperCase() : c))
        .join('')
    case 11:
      return word + String(Math.floor(random() * 32) + 1).padStart(2, '0') +
        String(Math.floor(random() * 13)).padStart(2, '0')
    case 12:
      return word.repeat(2 + Math.floor(random() * 2))
    case 13:
      return word.slice(0, -1) + word.slice(-1).toUpperCase()
    case 14:
      return mutate(random, mutate(random, word))
    default:
      return Array.from(word).reverse().join('').toUpperCase()
  }
}

const typo = (random: () => number, word: string) => {
  const chars = Array.from(word)
  if (chars.length === 0) return word
  const at = Math.floor(random() * chars.length)
  switch (Math.floor(random() * 3)) {
    case 0:
      chars.splice(at, 1)
      break
    case 1:
      chars.splice(at, 0, pick(random, Array.from('abcdefghijklmnopqrstuvwxyz')))
      break
    default:
      chars[at] = pick(random, Array.from('abcdefghijklmnopqrstuvwxyz'))
  }
  return chars.join('')
}

// characters from many places: what the lowercasing, the char indices, the sequences and the
// l33t table see differently between languages and runtimes
const FUZZ_ALPHABETS = [
  'abcdefghijklmnopqrstuvwxyz',
  'ABCDEFGHIJKLMNOPQRSTUVWXYZ',
  '0123456789',
  '!@#$%^&*()-_=+[]{};:,.<>/?|~`\'" \\',
  'àáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿßÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞ×÷¿¡',
  'İıŞşĞğŁłŒœŸſﬀﬁǅǈ',
  'αβγδεζηθικλμνξοπρστυφχψωΑΒΓΔΣΩς',
  'абвгдеёжзийклмнопрстуфхцчшщъыьэюяАБВГДЕЁЖЗИЙ',
  'あいうえおかきくけこアイウエオ漢字中文密码',
  'ابتثجحخدذرزسشصضطظعغفقكلمنهوي',
  'กขคงจฉชซ',
  '😀😃🙈🔥💩👍🏽🇩🇪🧑‍💻𝔘𝔫𝔦𝔠𝔬𝔡𝔢𐰊𐰂',
  '́̈‍ 　\t\n\r  ﻿\u0085​',
]

const fuzzString = (random: () => number): string => {
  // mostly short, some past the maximum length
  const length = random() < 0.05 ? 200 + Math.floor(random() * 200) : 1 + Math.floor(random() * 40)
  // a few alphabets per string, so runs of one script form
  const alphabets = Array.from({ length: 1 + Math.floor(random() * 3) }, () =>
    Array.from(pick(random, FUZZ_ALPHABETS)),
  )
  let result = ''
  let alphabet = alphabets[0]
  for (let k = 0; k < length; k += 1) {
    if (random() < 0.2) alphabet = pick(random, alphabets)
    result += pick(random, alphabet)
  }
  return result
}

const combos = (random: () => number, words: string[], count: number): string[] => {
  const result: string[] = []
  for (let n = 0; n < count; n += 1) {
    const wordCount = 1 + Math.floor(random() * 5)
    const delimiter = pick(random, DELIMITERS)
    const camel = random() < 0.25
    const parts: string[] = []
    for (let w = 0; w < wordCount; w += 1) {
      // most from the common words, some from the long tail
      const range = random() < 0.7 ? Math.min(words.length, 5000) : words.length
      let word = words[Math.floor(random() * range)]
      if (camel && w > 0) word = capitalize(word)
      if (random() < 0.15) word = deepMutate(random, word)
      parts.push(word)
    }
    result.push(parts.join(delimiter))
  }
  return result
}

const EMAIL_HOSTS = ['gmail.com', 'example.org', 'acme.co.uk']

const userInputCases = (random: () => number, words: string[], count: number): Case[] => {
  const result: Case[] = []
  for (let n = 0; n < count; n += 1) {
    const first = pick(random, words)
    const second = pick(random, words)
    const inputs = [first, `${first}.${second}@${pick(random, EMAIL_HOSTS)}`]
    if (random() < 0.3) inputs.push(capitalize(second), String(1950 + Math.floor(random() * 70)))
    if (random() < 0.1) inputs.push('')
    const base = pick(random, [first, second, inputs[1], first + second])
    result.push({ password: deepMutate(random, base), userInputs: inputs })
  }
  return result
}

// every case of the corpus, lazily, the shards take every n-th
function* corpus(spec: string): Generator<Case> {
  const [kind, language, amount] = spec.split(':')
  const random = createRandom(seedOf(spec))
  switch (kind) {
    case 'fixtures': {
      const wordSequences = require(`${process.cwd()}/packages/languages/en/src/wordSequences.json`)
      yield* buildCorpus({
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
      return
    }
    case 'words':
      for (const word of languageWords(language)) yield { password: word }
      return
    case 'mutations': {
      const k = Number(amount ?? 3)
      for (const word of languageWords(language)) {
        // seeded per word, so a shard gives the same cases as a full run
        const wordRandom = createRandom(seedOf(spec + word))
        for (let m = 0; m < k; m += 1) yield { password: deepMutate(wordRandom, word) }
      }
      return
    }
    case 'combos':
      for (const password of combos(random, languageWords(language), Number(amount))) {
        yield { password }
      }
      return
    case 'user-inputs':
      yield* userInputCases(random, languageWords(language), Number(amount))
      return
    case 'fuzz': {
      const count = Number(language)
      for (let n = 0; n < count; n += 1) {
        yield { password: random() < 0.1 ? repeatsAndSequences(random, 1)[0] : fuzzString(random) }
      }
      return
    }
    default:
      throw new Error(`unknown corpus ${spec}`)
  }
}

const main = () => {
  const factory = new core.ZxcvbnFactory(optionsFor(config))
  const write = (line: string) => process.stdout.write(`${line}\n`)
  write(JSON.stringify({ meta: { config, corpus: corpusSpec, referenceYear: new Date().getFullYear() } }))
  let index = 0
  for (const testCase of corpus(corpusSpec)) {
    if (index % shardCount === shard) {
      const withMatches = matchesEvery > 0 && index % matchesEvery === 0
      write(JSON.stringify({ index, ...runCase(factory, testCase, withMatches) }))
    }
    index += 1
  }
}

main()
