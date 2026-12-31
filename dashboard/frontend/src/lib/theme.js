// The themes the page can wear, by the name each has in app.css and in what the
// browser keeps. Solarized is `light` there: a browser may hold that name from
// when the page had one light theme.
export const THEMES = [
  { name: 'white', label: 'White' },
  { name: 'dark', label: 'Dark' },
  { name: 'light', label: 'Solarized' },
]

const KEY = 'xrfd_theme'

// The theme `storage` holds; dark where it holds none, or a name no theme has.
export function keptTheme(storage) {
  const kept = storage.getItem(KEY)
  return THEMES.some(({ name }) => name === kept) ? kept : 'dark'
}

export function keepTheme(storage, name) {
  storage.setItem(KEY, name)
}
