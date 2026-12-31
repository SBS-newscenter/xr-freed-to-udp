// Holds the page's look to its rules: the themes are blocks of the same names,
// a colour stands in a theme and nowhere else, and letters can be read. It reads
// the sources alone, so it needs neither a build nor a browser.
import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'
import { test } from 'node:test'
import { THEMES, keepTheme, keptTheme } from '../src/lib/theme.js'

const SRC = new URL('../src/', import.meta.url)
const read = (path) => readFileSync(new URL(path, SRC), 'utf8')

const css = read('app.css').replace(/\/\*.*?\*\//gs, '')
const THEME_BLOCK = /\[data-theme='([^']+)'\]\s*\{([^}]*)\}/g

// The `name: value` pairs of a block's text.
const declarations = (body) =>
  body.split(';').map((line) => line.split(/:(.*)/s).map((part) => part.trim())).filter(([name]) => name)

const themes = new Map([...css.matchAll(THEME_BLOCK)].map(([, name, body]) => [name, new Map(declarations(body))]))
const parts = css.replace(THEME_BLOCK, '')

// WCAG's contrast of two `#rrggbb` colours, 1 to 21.
function contrast(one, other) {
  const luminance = (hex) => {
    const [r, g, b] = [1, 3, 5]
      .map((at) => parseInt(hex.slice(at, at + 2), 16) / 255)
      .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b
  }
  const [dark, light] = [luminance(one), luminance(other)].sort((a, b) => a - b)
  return (light + 0.05) / (dark + 0.05)
}

// Goes red when a name is added to one theme and not to the others.
test('every theme holds the same names', () => {
  const names = (theme) => [...themes.get(theme).keys()].sort()
  for (const theme of themes.keys()) assert.deepEqual(names(theme), names('dark'), theme)
})

// Goes red when a theme's block or its line in THEMES is taken out alone.
test('the menu offers every theme the style sheet has', () => {
  assert.deepEqual(THEMES.map(({ name }) => name).sort(), [...themes.keys()].sort())
})

// Goes red when a part is given `#fff`, `white` or `rgb(…)`: what is left of a
// colour's declaration, its names and lengths aside, is one of a few words.
test('no colour stands in a part of the style sheet', () => {
  const WORDS = new Set(['none', 'solid', 'inherit', 'currentColor'])
  const PAINTS = /^(--.*|color|background.*|border.*|outline.*|box-shadow|text-shadow|fill|stroke|.*-color)$/
  for (const [, selector, body] of parts.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    for (const [name, value] of declarations(body)) {
      if (!PAINTS.test(name)) continue
      const rest = value.replace(/var\(--[\w-]+\)/g, ' ').split(/\s+/).filter((word) => word && !/^[\d.]+(px|%)?$/.test(word))
      for (const word of rest) assert.ok(WORDS.has(word), `${selector.trim()} { ${name}: ${value} }`)
    }
  }
})

// Goes red when a component is given a style, a `fill` or a `stroke` of its own.
test('no colour stands in a component', () => {
  const components = readdirSync(SRC, { recursive: true }).filter((path) => path.endsWith('.svelte'))
  assert.ok(components.length > 1)
  for (const path of components) {
    assert.doesNotMatch(read(path), /<style|\s(style|fill|stroke|color)[=:]|#[0-9a-f]{3,8}\b/i, path)
  }
})

// Goes red when a part asks for a name no theme has, which a browser passes over
// in silence, or when a name is left that no part asks for.
test('every name is given and used', () => {
  const root = parts.match(/:root\s*\{([^}]*)\}/)[1]
  const given = [...themes.get('dark').keys(), ...declarations(root).map(([name]) => name)].filter((name) => name.startsWith('--'))
  const used = new Set([...parts.matchAll(/var\((--[\w-]+)\)/g)].map(([, name]) => name))
  assert.deepEqual([...used].sort(), given.sort())
})

// Goes red when white's or dark's faint text is made fainter. Solarized's own
// colours are softer than this and stay as they are.
test('letters stand out from their ground in white and dark', () => {
  const GROUNDS = {
    '--ink': ['--ground', '--card', '--hover', '--chosen'],
    '--ink-soft': ['--card'],
    '--ink-faint': ['--ground', '--card'],
    '--green-ink': ['--green-ground'],
    '--orange-ink': ['--orange-ground', '--card'],
    '--red-ink': ['--red-ground', '--card', '--hover'],
  }
  for (const theme of ['white', 'dark']) {
    const colour = themes.get(theme)
    for (const [ink, grounds] of Object.entries(GROUNDS)) {
      for (const ground of grounds) {
        const found = contrast(colour.get(ink), colour.get(ground))
        assert.ok(found >= 4.5, `${theme}: ${ink} on ${ground} is ${found.toFixed(2)} to 1`)
      }
    }
  }
})

// Goes red when Solarized's name is changed, or when an unknown name is worn.
test('the theme a browser kept goes on, and the page is dark without one', () => {
  const storage = (kept) => ({ getItem: () => kept, setItem(_, name) { kept = name } })
  assert.equal(THEMES.find(({ label }) => label === 'Solarized').name, 'light')
  for (const kept of ['white', 'dark', 'light']) assert.equal(keptTheme(storage(kept)), kept)
  for (const kept of [null, '', 'monokai']) assert.equal(keptTheme(storage(kept)), 'dark')
  const browser = storage(null)
  keepTheme(browser, 'white')
  assert.equal(keptTheme(browser), 'white')
})
