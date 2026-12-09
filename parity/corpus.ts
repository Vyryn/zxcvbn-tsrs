// The passwords the parity fixtures are generated for. Deterministic: the
// same reference data always gives the same corpus.

export interface Case {
  password: string
  userInputs?: string[]
}

// mulberry32, a small seeded generator so the corpus never changes
export const createRandom = (seed: number) => {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = state
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

const HANDPICKED: string[] = [
  '',
  'a',
  'A',
  '1',
  '!',
  ' ',
  '  ',
  'aa',
  'zxcvbn',
  'qwER43@!',
  'Tr0ub4dour&3',
  'correcthorsebatterystaple',
  'coRrecth0rseba++ery9.23.2007staple$',
  'p@ssword',
  'p@$$w0rd',
  'P4$$w0rd',
  'password',
  'Password1',
  'password1!',
  'drowssap',
  'D0g..................',
  'abcdefghijk987654321',
  'neverforget13/3/1997',
  '1qaz2wsx3edc',
  'temppass22',
  'briansmith',
  'briansmith4mayor',
  'viking',
  'thx1138',
  'ScoRpi0ns',
  'do you know',
  'ryanhunter2000',
  'rianhunter2000',
  'asdfghju7654rewq',
  'AOEUIDHG&*()LS_',
  '12345678',
  'defghi6789',
  'rosebud',
  'Rosebud',
  'ROSEBUD',
  'rosebuD',
  'ros3bud99',
  'r0s3bud99',
  'R0$38uD99',
  'verlineVANDERMARK',
  'eheuczkqyq',
  'rWibMFACxAUGZmxhVncy',
  'Ba9ZyWABu99[BK#6MBgbH88Tofv)vs$w',
  'oneTwoThree',
  'one-two-three',
  'one two three four',
  'first_second_third',
  'MondayTuesdayWednesday',
  'january.february.march',
  'springsummerautumnwinter',
  'mercury_venus_earth_mars',
  'alpha-bravo-charlie-delta',
  'one..two..three',
  'one-_two',
  'pass;word|123',
  'a-b-c-d',
  'hello world how are you',
  'hello--world',
  'p|_|ppy',
  '|-|e|_|o',
  'vvorld',
  '/\\/\\onkey',
  '|<itten',
  '()()()',
  '((()))',
  'aaaaaa',
  'aaaaaaaaaaaaaaaaaaaa',
  'abcabcabc',
  'aabaabaabaab',
  'batterybatterybattery',
  '123123123',
  '\u{1F600}\u{1F600}\u{1F600}',
  'pass\u{1F600}word',
  '\u{1F600}abc\u{1F601}',
  'über',
  'Straße',
  'STRASSE',
  'İstanbul',
  'ΣΊΣΥΦΟΣ',
  'пароль',
  '密码123',
  'café',
  'ÉCOLE',
  '2000',
  '1990s',
  '2023',
  '1850',
  '01/01/2001',
  '1.1.91',
  '1-1-1991',
  '19911231',
  '31121991',
  '111504',
  '2015_06_04',
  '12 12 1912',
  'zyxwvu',
  'abcdef',
  'ABCDEF',
  '9753',
  '13579',
  'acegik',
  'qwertz',
  'azerty',
  'йцукен',
  'qwertyuiop',
  'QWERTYUIOP',
  'qWeRtY',
  '!@#$%^',
  '1qaz',
  'zaq1xsw2',
  '7894561230',
  '159753',
  'poiuytrewq',
  'asdf',
  'asdfjkl;',
  'jkl;',
  '\n\n',
  'tab\there',
  'x'.repeat(300),
  'ab'.repeat(150),
  'correcthorse'.repeat(30),
  'a\u{1F600}'.repeat(130),
  'iloveyou',
  'ILoveYou2',
  'monkey123',
  'letmein!',
  'trustno1',
  'dragon',
  'football',
  'shadow99',
  'superman1',
  'm4n4g3r',
  '3l1te',
  'h4x0r',
  'l33t5p34k',
  'ph0n3b00k',
  'sp4c3sh1p',
  'w1nd0w',
  'b4n4n4',
  '$h1tty',
  'n00b',
  '1337',
  'Abcd1234!',
  'Summer2024!',
  'Winter2019',
  'qwerty2023',
  'john1985',
  'mary.smith@example.com',
  'staple battery horse correct',
  'four score and seven years ago',
  'the quick brown fox',
  'thequickbrownfox',
  'TheQuickBrownFox',
  'wordpasssword',
  'passwordpassword',
  'paSSword',
  'PASSword',
  'passWORD',
  'pASSWORD',
  '!password',
  'password!!!!',
  '...password...',
  'p.a.s.s.w.o.r.d',
  'p-a-s-s-w-o-r-d',
  '_-_-_-',
  '.-.-.-',
  '\\\\\\\\',
  '////',
  '::::',
  'a/b/c',
  'a\\b\\c',
  'one/two/three',
  'one\\two\\three',
  'one|two|three',
]

const USER_INPUT_CASES: Case[] = [
  { password: 'briansmith', userInputs: ['brian', 'smith'] },
  { password: 'BrianSmith1985', userInputs: ['brian', 'smith', '1985'] },
  { password: 'b0bth3build3r', userInputs: ['bob', 'builder'] },
  { password: 'r3vor', userInputs: ['rover'] },
  { password: 'myappname2024', userInputs: ['myAppName'] },
  { password: 'jdoe@example', userInputs: ['jdoe@example.com', 'jdoe'] },
  { password: 'zxcvbnZXCVBN', userInputs: ['zxcvbn'] },
  { password: 'acmewidgets', userInputs: ['acme', 'widgets', 'acme'] },
  { password: 'passwordacme', userInputs: ['password'] },
  { password: 'ACMEcorp', userInputs: ['İstanbul', 'ACME'] },
  { password: 'smithbrian', userInputs: ['brian', 'smith'] },
  { password: 'nairb', userInputs: ['brian'] },
  { password: 'brianbrianbrian', userInputs: ['brian'] },
  { password: 'brian-smith-jones', userInputs: ['brian', 'smith', 'jones'] },
  { password: 'xy', userInputs: ['', 'x', 'xy'] },
  { password: 'hunter2', userInputs: ['hunter'] },
  { password: 'hvnter2', userInputs: ['hunter'] },
  { password: 'emoji\u{1F600}name', userInputs: ['emoji\u{1F600}name'] },
]

export const L33T: Record<string, string> = {
  a: '4',
  e: '3',
  i: '1',
  o: '0',
  s: '$',
  t: '7',
  l: '|',
  u: '|_|',
  w: 'vv',
  h: '|-|',
  k: '|<',
  m: '/\\/\\',
  x: '><',
}

export const DELIMITERS = ['', ' ', '-', '_', '.', '', '', '!', '1', '/', '|']

export interface Data {
  passwords: string[]
  words: string[][]
  wordSequences: string[][]
  graphs: Record<string, Record<string, (string | null)[]>>
}

export const pick = <T>(random: () => number, list: T[]) =>
  list[Math.floor(random() * list.length)]

export const capitalize = (word: string) => word.charAt(0).toUpperCase() + word.slice(1)

export const leet = (random: () => number, word: string, rate: number) =>
  Array.from(word)
    .map((c) => (L33T[c] && random() < rate ? L33T[c] : c))
    .join('')

export const mutate = (random: () => number, word: string) => {
  switch (Math.floor(random() * 9)) {
    case 0:
      return capitalize(word)
    case 1:
      return word.toUpperCase()
    case 2:
      return leet(random, word, 0.5)
    case 3:
      return leet(random, word, 1)
    case 4:
      return Array.from(word).reverse().join('')
    case 5:
      return word + String(1950 + Math.floor(random() * 80))
    case 6:
      return word + '!'
    case 7:
      return word.slice(0, -1) + word.slice(-1).toUpperCase()
    default:
      return word
  }
}

const sampledPasswords = (random: () => number, { passwords }: Data) => {
  const result: string[] = []
  for (let index = 0; index < passwords.length; index += 197) {
    result.push(passwords[index])
    result.push(mutate(random, passwords[index]))
  }
  return result
}

const wordCombos = (random: () => number, { words }: Data, count: number) => {
  const result: string[] = []
  for (let n = 0; n < count; n += 1) {
    const wordCount = 1 + Math.floor(random() * 4)
    const delimiter = pick(random, DELIMITERS)
    const camel = random() < 0.2
    const parts: string[] = []
    for (let w = 0; w < wordCount; w += 1) {
      // the shorter part of each list, a word of the long tail is mostly
      // matched as bruteforce
      const list = pick(random, words)
      let word = list[Math.floor(random() * Math.min(list.length, 3000))]
      if (camel && w > 0) {
        word = capitalize(word)
      } else if (random() < 0.15) {
        word = mutate(random, word)
      }
      parts.push(word)
    }
    let password = parts.join(camel ? '' : delimiter)
    if (random() < 0.25) {
      password += String(Math.floor(random() * 100))
    }
    result.push(password)
  }
  return result
}

const sequenceCombos = (
  random: () => number,
  { wordSequences }: Data,
  count: number,
) => {
  const result: string[] = []
  for (let n = 0; n < count; n += 1) {
    const list = pick(random, wordSequences)
    const length = 2 + Math.floor(random() * Math.min(4, list.length - 1))
    const start = Math.floor(random() * (list.length - length + 1))
    let words = list.slice(start, start + length)
    if (random() < 0.3) {
      words = words.reverse()
    }
    const style = Math.floor(random() * 6)
    if (style === 0) {
      result.push(words.map((word, index) => (index ? capitalize(word) : word)).join(''))
    } else if (style === 1) {
      result.push(words.map(capitalize).join(''))
    } else if (style === 2) {
      result.push(words.join(pick(random, [' ', '-', '_', '.', '..', '-_'])))
    } else if (style === 3) {
      result.push(words.join('') + String(Math.floor(random() * 1000)))
    } else if (style === 4) {
      result.push(words.map((word) => leet(random, word, 0.4)).join('-'))
    } else {
      result.push(words.join(''))
    }
  }
  return result
}

const keyboardWalks = (random: () => number, { graphs }: Data, count: number) => {
  const result: string[] = []
  const names = Object.keys(graphs)
  for (let n = 0; n < count; n += 1) {
    const graph = graphs[pick(random, names)]
    const keys = Object.keys(graph)
    let key = pick(random, keys)
    let password = key
    const length = 3 + Math.floor(random() * 10)
    let direction = Math.floor(random() * 6)
    for (let k = 1; k < length; k += 1) {
      if (random() < 0.3) {
        direction = Math.floor(random() * graph[key].length)
      }
      const adjacent = graph[key][direction]
      if (!adjacent) {
        break
      }
      const shifted = adjacent.length > 1 && random() < 0.2
      key = adjacent.charAt(0)
      password += shifted ? adjacent.charAt(1) : key
    }
    result.push(password)
  }
  return result
}

const pad = (value: number) => String(value).padStart(2, '0')

const dates = (random: () => number, count: number) => {
  const result: string[] = []
  for (let n = 0; n < count; n += 1) {
    const year = 1900 + Math.floor(random() * 140)
    const month = 1 + Math.floor(random() * 12)
    const day = 1 + Math.floor(random() * 31)
    const separator = pick(random, ['', '', '/', '-', '.', '_', ' ', '\\'])
    const shortYear = random() < 0.4 ? pad(year % 100) : String(year)
    const padded = random() < 0.5
    const dd = padded ? pad(day) : String(day)
    const mm = padded ? pad(month) : String(month)
    const order = Math.floor(random() * 3)
    const parts =
      order === 0 ? [dd, mm, shortYear] : order === 1 ? [mm, dd, shortYear] : [shortYear, mm, dd]
    const prefix = random() < 0.3 ? pick(random, ['love', 'Born', 'x', 'me@']) : ''
    result.push(prefix + parts.join(separator))
  }
  return result
}

export const RANDOM_CHARACTERS =
  'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()-_=+[]{};:,.<>/?|~ '

export const randomStrings = (random: () => number, count: number) => {
  const result: string[] = []
  for (let n = 0; n < count; n += 1) {
    const length = 4 + Math.floor(random() * 20)
    let password = ''
    for (let k = 0; k < length; k += 1) {
      password += RANDOM_CHARACTERS.charAt(Math.floor(random() * RANDOM_CHARACTERS.length))
    }
    result.push(password)
  }
  return result
}

export const repeatsAndSequences = (random: () => number, count: number) => {
  const result: string[] = []
  for (let n = 0; n < count; n += 1) {
    const kind = Math.floor(random() * 4)
    if (kind === 0) {
      const base = randomStrings(random, 1)[0].slice(0, 1 + Math.floor(random() * 4))
      result.push(base.repeat(2 + Math.floor(random() * 4)))
    } else if (kind === 1) {
      const start = 32 + Math.floor(random() * 90)
      const delta = pick(random, [1, -1, 2, -2, 3, 5])
      const length = 3 + Math.floor(random() * 8)
      let password = ''
      for (let k = 0; k < length; k += 1) {
        const code = start + delta * k
        if (code < 32 || code > 126) break
        password += String.fromCharCode(code)
      }
      result.push(password)
    } else if (kind === 2) {
      result.push('abc'.repeat(2) + randomStrings(random, 1)[0].slice(0, 3) + 'xyz')
    } else {
      result.push(randomStrings(random, 1)[0].slice(0, 3) + '1234567890'.slice(Math.floor(random() * 5)))
    }
  }
  return result
}

export const buildCorpus = (data: Data): Case[] => {
  const random = createRandom(20261209)
  const passwords = [
    ...HANDPICKED,
    ...sampledPasswords(random, data),
    ...wordCombos(random, data, 450),
    ...sequenceCombos(random, data, 200),
    ...keyboardWalks(random, data, 200),
    ...dates(random, 150),
    ...randomStrings(random, 150),
    ...repeatsAndSequences(random, 150),
  ]
  const seen = new Set<string>()
  const cases: Case[] = []
  passwords.forEach((password) => {
    if (!seen.has(password)) {
      seen.add(password)
      cases.push({ password })
    }
  })
  return [...cases, ...USER_INPUT_CASES]
}
