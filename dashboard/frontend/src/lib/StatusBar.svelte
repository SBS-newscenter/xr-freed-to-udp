<script>
  export let s
  function fmtUp(x){const d=Math.floor(x/86400),h=Math.floor(x%86400/3600),m=Math.floor(x%3600/60);
    return (d?d+'d ':'')+(h?h+'h ':'')+m+'m '+(x%60)+'s'}
  // '?' until the device's first line: nothing is known yet, so nothing has failed.
  $: rtr = {'Y':'OK (80ms)','?':'-'}[s.rtr] ?? 'FAILED'
</script>

<div class="figures">
  <div class="card"><span class="label">Uptime</span><b>{fmtUp(s.up)}</b></div>
  <div class="card"><span class="label">FreeD rate</span><b>{(s.fps||0).toFixed(2)} fps</b></div>
  <div class="card" class:warn={s.dhcpFail>0}><span class="label">DHCP renew</span><b>{s.dhcpOk} / {s.dhcpFail} fail</b></div>
  <div class="card" class:bad={rtr==='FAILED'}><span class="label">RTR patch</span><b>{rtr}</b></div>
  <div class="card"><span class="label">Frames</span><b>{(s.rx||0).toLocaleString()}</b></div>
  {#if s.conflict}<div class="card bad"><span class="label">IP conflict</span><b>DETECTED</b></div>{/if}
</div>
