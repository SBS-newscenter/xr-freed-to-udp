<script>export let log = []</script>

<div class="card log">
  {#each log as e}<div class={e.k}><time>{e.t}</time>{e.m}</div>{/each}
</div>
