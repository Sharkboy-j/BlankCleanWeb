;(() => {
  const script = document.currentScript
  const payload = Uint8Array.from(script.dataset.boot.match(/../g), (pair) => parseInt(pair, 16))
  const { id, robots, minPasswordLength = 15 } = JSON.parse(new TextDecoder().decode(payload))
  script.removeAttribute('data-boot')
  const headers = { 'Content-Type': 'application/json', 'X-BlankClean': '1', 'X-BlankClean-Tab': id }
  let leaving = false
  let backgroundUnit = null
  function savedRobots(previous = []) {
    // The server stores the original model code. Keep cloud profiles separate
    // from local profiles even when they share the same model code.
    const local = new Map(Array.isArray(previous) ? previous.map((robot) => [robot?.unit, robot]) : [])
    const partners = { ec: 'ecovacs', eu: 'eufy', ty: 'tuya' }
    return robots.map(({ unit, model }) => {
      if (cloudSlot(unit)) {
        const prefix = unit.slice(0, 2)
        if (prefix === 'rr') model = model.replace('.vacuum.', '.cloud.')
        else if (partners[prefix]) model = partners[prefix] + '.cloud.' + model
        else model = dreameIds.get(model)
      }
      const cached = local.get(unit)
      return { unit, slot: unit, model, alias: cached?.alias, auto: cached?.auto ?? true }
    })
  }
  function syncMapVisibility() {
    const unit = document.hidden && demo === false && data.cloud && profile()?.mapIntervalMs &&
      atlas.editing === false && window.privacyUI?.blocked !== true ? data.unit : null
    if (leaving || backgroundUnit === unit) return
    backgroundUnit = unit
    invoke('map_background', { unit }).catch(() => {
      if (backgroundUnit === unit) backgroundUnit = undefined
    })
  }
  window.addEventListener('DOMContentLoaded', () => {
    document.addEventListener('visibilitychange', syncMapVisibility)
  })
  async function invoke(name, args = {}) {
    if (name === 'fetch_map' && profile()?.mapIntervalMs) {
      args = { ...args, hidden: document.hidden }
      syncMapVisibility()
    }
    if (name === 'pair' || name === 'map_access' || name === 'xiaomi_mode' || (name === 'device' && args.op === 'disconnect'))
      backgroundUnit = null
    const res = await fetch('/api/' + name, {
      method: 'POST',
      headers,
      cache: 'no-store',
      body: JSON.stringify(args),
      keepalive: name === 'leave' || name === 'map_background' || (name === 'device' && args.op === 'exit'),
    })
    if (res.status === 401 || res.status === 410) {
      if (leaving === false) location.replace('/')
      throw tr('Сеанс подключения завершён.')
    }
    if (res.ok === false) throw 'BlankClean · HTTP ' + res.status
    const reply = await res.json()
    // При недоступном Wi-Fi контроллер возвращает причину вместе с предложением входа через Xiaomi Home.
    if (name === 'pair' && reply?.offerXiaomi === true) return reply
    if (typeof reply?.error === 'string') throw reply.error
    return reply
  }
  async function logout() {
    const res = await fetch('/logout', { method: 'POST', headers })
    if (res.ok) location.replace('/')
    else throw Error('HTTP ' + res.status)
  }
  async function changePassword(current, password) {
    const res = await fetch('/password', {
      method: 'POST',
      headers,
      cache: 'no-store',
      body: JSON.stringify({ current, password }),
    })
    if (res.ok || res.status === 401) {
      leaving = true
      if (res.ok) {
        try {
          sessionStorage.setItem('bc.passwordChanged', 'yes')
        } catch {}
      }
      location.replace('/')
    }
    return res.status
  }
  const compact = matchMedia('(max-width: 880px)')
  window.blankWeb = { invoke, savedRobots, logout, changePassword, minPasswordLength, compact }
  window.addEventListener('pagehide', (event) => {
    if (event.persisted) return
    leaving = true
    invoke('leave').catch(() => {})
  })
  window.addEventListener('pageshow', (event) => {
    if (event.persisted) location.reload()
  })
  if ('serviceWorker' in navigator) navigator.serviceWorker.register('/sw.js').catch(() => {})
})()
