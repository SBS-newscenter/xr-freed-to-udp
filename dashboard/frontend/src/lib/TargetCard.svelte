<script>
  import { postCmd } from './api.js'
  export let t
  function toggle(){
    postCmd('target '+t.n+' '+(t.on?'off':'on')).then(r=>{ if(r && r.startsWith('ERR')) alert(r) })
  }
  function edit(){
    const ip=prompt('Target '+t.n+' IP:',t.ip); if(ip===null)return
    const port=prompt('Target '+t.n+' port:',t.port); if(port===null)return
    postCmd('target '+t.n+' set '+ip.trim()+' '+port.trim()).then(r=>alert(r))
  }
  $: badge = t.on ? (t.state==='B'?'BACKOFF':(t.state==='C'?'NO SOCKET':'ON')) : 'OFF'
  $: cls = t.on ? ((t.state==='B'||t.state==='C')?'held':'on') : 'off'
</script>

<div class="card target" class:off={!t.on}>
  <header><h3>Target {t.n}</h3><span class="badge {cls}">{badge}</span></header>
  <div>{t.ip} : {t.port}</div>
  <div class="counts">
    <div><span class="label">ok</span><b>{t.ok.toLocaleString()}</b></div>
    <div><span class="label">fail</span><b class:failed={t.fail>0}>{t.fail}</b></div>
    <div><span class="label">skip</span><b>{t.skip}</b></div>
  </div>
  <div class="buttons">
    <button class:stop={t.on} on:click={toggle}>{t.on?'Turn OFF':'Turn ON'}</button>
    <button on:click={edit}>Edit IP/Port</button>
  </div>
</div>
