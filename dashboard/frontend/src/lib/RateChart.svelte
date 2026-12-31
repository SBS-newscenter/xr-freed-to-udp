<script>
  export let history = []
  $: max = Math.max(60, ...history)
  $: pts = history.map((v,i)=>`${(i/Math.max(1,history.length-1))*100},${100-(v/max)*100}`).join(' ')
</script>

<div class="card rate">
  <span class="label">FreeD rate, the last readings</span>
  <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><polyline points={pts}/></svg>
</div>
