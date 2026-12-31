<script>
  import { THEMES, keepTheme, keptTheme } from './theme.js'
  let theme = keptTheme(localStorage)
  $: document.documentElement.dataset.theme = theme
  function pick(name) { theme = name; keepTheme(localStorage, name) }
</script>

<!-- The browser itself opens the menu, and closes it at Escape or a click beside it. -->
<button class="icon" popovertarget="themes" title="Theme" aria-label="Theme">
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5z"/></svg>
</button>
<div class="menu" id="themes" popover>
  {#each THEMES as { name, label } (name)}
    <button popovertarget="themes" popovertargetaction="hide" aria-pressed={theme === name} on:click={() => pick(name)}>
      <!-- It wears its own theme, so its colour is that theme's ground. -->
      <i class="swatch" data-theme={name}></i>{label}
    </button>
  {/each}
</div>
