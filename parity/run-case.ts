// One check of zxcvbn-ts, in the format of the parity fixtures.
import { Case } from './corpus'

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
export const number = (value: number) => (Number.isFinite(value) ? value : String(value))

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

export const runCase = (factory: any, { password, userInputs }: Case, withMatches: boolean) => {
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


