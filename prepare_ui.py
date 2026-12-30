"""Connect the browser transport and integrations to a copy of the BlankClean UI."""

import shutil
import sys
from pathlib import Path

source, target = map(Path, sys.argv[1:])
shutil.copytree(source, target, ignore=shutil.ignore_patterns("updates.js", "updates.css", ".DS_Store"))


def adapt(filename, edits):
    # Fail the build if the desktop layout changes so we never serve a partially adapted page.
    path = target / filename
    content = path.read_text(encoding="utf-8")
    for anchor, replacement in edits:
        if isinstance(anchor, tuple):
            start, end = anchor
            begin = content.index(start)
            anchor = content[begin:content.index(end, begin + len(start))]
        if content.count(anchor) != 1:
            raise ValueError(f"{filename}: не найден однозначный фрагмент {anchor[:80]}")
        content = content.replace(anchor, replacement)
    path.write_text(content, encoding="utf-8")


adapt("index.html", [
    ('    <script defer src="updates.js"></script>\n', ''),
    ('    <link rel="stylesheet" href="updates.css" />\n', ''),
    ('<button id="updatesTab"', '<button hidden id="updatesTab"'),
])
(target / "platform.js").write_text(
    """const platform = { name: 'Web', isMac: false }
document.documentElement.dataset.platform = platform.name
blankWeb.setupIntegrations()
""", encoding="utf-8")
adapt("language.js", [
    (("  if (!macOS) {", "\n}"), "  return blankWeb.translate(result)"),
    ("  if (message === 'dock.wait')", """  if (message === 'reconnect.cloud')
    return phrase(
      'Для управления через Xiaomi Home оставьте IP-адрес пустым.',
      'Leave the IP address blank for Xiaomi Home control.',
    )
  if (message === 'dock.wait')"""),
])
adapt("app.js", [
    (("const invoke = ", "const command = "), "const invoke = blankWeb.invoke\n"),
    ("function update() {", """function update() {
  blankWeb.commandProgress()"""),
    ("!window.__TAURI__?.core", "fleet.bots.size === 0"),
    ("if (method !== 'switch') setAuto(", "if (method !== 'switch' && method !== 'saved') setAuto("),
    ("function transform() {", "function transform(panning = false) {"),
    ("  atlas.sync()\n}\nfunction flatProjection", """  if (panning && markings.active === false) atlas.positionFlatLayers()
  else atlas.sync()
}
function flatProjection"""),
    ("function setZoom(z) {", """function setZoom(z, pinch) {
  const previousZoom = zoom"""),
    ("  if (zoom <= 1) {", """  if (pinch) {
    // Удерживаем точку карты под серединой жеста даже при переходе через 100%.
    const bounds = vp.getBoundingClientRect()
    const cx = bounds.left + bounds.width / 2
    const cy = bounds.top + bounds.height / 2
    const ratio = zoom / previousZoom
    return panFlatTo(
      pinch.to.x - cx - (pinch.from.x - cx - dx) * ratio,
      pinch.to.y - cy - (pinch.from.y - cy - dy) * ratio,
    )
  }
  if (zoom <= 1) {"""),
    ("(zoom <= 1 || e.button !== 0)", "((zoom <= 1 && e.pointerType !== 'touch') || e.button !== 0)"),
    (("  const maxX = (vp.clientWidth", "vp.onpointerup ="), """  panFlatTo(drag[2] + x, drag[3] + y)
}
function panFlatTo(x, y) {
  const range = blankWeb.compact.matches ? Math.max(1, zoom - 0.3) : Math.max(0.55, zoom - 0.7)
  const maxX = vp.clientWidth * range / 2
  const maxY = vp.clientHeight * range / 2
  dx = Math.min(maxX, Math.max(-maxX, x))
  dy = Math.min(maxY, Math.max(-maxY, y))
  transform(true)
}
"""),
    ("vp.onlostpointercapture =\n    () => {", """vp.onlostpointercapture =
    (event) => {
      // При переходе захвата с картинки на viewport прежний элемент тоже сообщает о потере захвата.
      if (event?.type === 'lostpointercapture' && (event.target !== vp || drag?.[4] !== event.pointerId)) return"""),
])
adapt("markings.js", [
    ("  function render() {", """  function renderSave(progress = '') {
    const working = progress !== ''
    save.setAttribute('aria-busy', String(working))
    save.disabled = working || (pending === false && ready() === false)
    if (working) save.textContent = progress
    else if (pending) save.textContent = tr('Обновить карту')
    else save.textContent = roomMode() ? profile().controls.tools[key] : t('Сохранить на роботе', 'Save to robot')
  }
  function render() {"""),
    (("    save.disabled = ready() === false", "    select.hidden = add.hidden"), "    renderSave()\n"),
    ("    loadScene(scene, tools, key, settingsMode() ? chosen[0] : null)", """    loadScene(scene, tools, key, settingsMode() ? chosen[0] : null)
    toast(t('Изменения на карте подтверждены.', 'Map changes confirmed.'))"""),
    ("    save.disabled = false\n  }\n  function beginEdit", """    renderSave()
  }
  function beginEdit"""),
    (("        save.disabled = true\n        await refreshMap(true)", "\n      }"), """        renderSave(t('Обновляю карту…', 'Refreshing map…'))
        try {
          await refreshMap(true)
        } finally {
          if (pending) renderSave()
        }"""),
    ("    saving = busy = panel.inert = true", """    saving = busy = panel.inert = true
    renderSave(t('Проверяю карту…', 'Checking map…'))"""),
    ("      const result = await engineering.track(action(key)", """      renderSave(key === 'mergeRooms' ? t('Объединяю комнаты…', 'Merging rooms…')
        : key === 'splitRoom' ? t('Разделяю комнату…', 'Splitting room…')
        : t('Сохраняю изменения…', 'Saving changes…'))
      const result = await engineering.track(action(key)"""),
    ("      save.disabled = true\n      save.textContent = tr('Обновить карту')",
     "      renderSave(t('Жду новую карту…', 'Waiting for updated map…'))"),
    ("      saving = panel.inert = false", """      saving = panel.inert = false
      if (session === version && active() && pending === false) {
        renderSave()
        toast(note.textContent)
      }"""),
    ("  function reset() {\n    quickPending = null", """  function reset() {
    if (quickPending) {
      quickPending = null
      blankWeb.commandProgress()
    }"""),
    ("    }\n    if (pending === false) return\n    if (retriesLeft > 0)", """      blankWeb.commandProgress()
    }
    if (pending === false) return
    if (retriesLeft > 0)"""),
    ("    get active() { return active() },", """    get saving() { return saving },
    get quickSaving() { return quickPending != null },
    get active() { return active() },"""),
])
adapt("deerma/layers.js", [
    (("  const key = 'bc5.deermaLayers'", "  const panel = "), """  const key = 'bc5.deermaLayers'
  const visible = { names: true, settings: true, ground: true, obstacles: true }
  const storageKey = layer => blankWeb.compact.matches && (layer === 'names' || layer === 'settings')
    ? 'mobile.' + layer : layer
  function savedLayers() {
    try { return JSON.parse(localStorage.getItem(key)) } catch { return null }
  }
  function readLayers() {
    const saved = savedLayers()
    for (const layer of Object.keys(visible)) {
      const name = storageKey(layer)
      visible[layer] = typeof saved?.[name] === 'boolean' ? saved[name] : name === layer
    }
  }
  readLayers()
  blankWeb.compact.addEventListener('change', () => {
    readLayers()
    for (const toggle of panel.querySelectorAll('input')) toggle.checked = visible[toggle.name]
    atlas.invalidate()
  })

"""),
    ("JSON.stringify(visible)", "JSON.stringify({ ...savedLayers(), [storageKey(layer)]: toggle.checked })"),
])
adapt("network.js", [
    ("window.__TAURI__?.core && fleet.bots.size === 0", "fleet.bots.size === 0"),
])
adapt("fleet.js", [
    ("    const cache = JSON.parse(localStorage.getItem(storage) || '{}')", """    let cache = {}
    try {
      cache = JSON.parse(localStorage.getItem(storage) || '{}') || {}
    } catch {}"""),
    ("for (const entry of cache.robots || [])", "for (const entry of blankWeb.savedRobots(cache.robots))"),
    ("scanning || authBusy || !window.__TAURI__?.core", "scanning || authBusy"),
    ("auto: method === 'switch' ? !!old?.auto : saved,",
     "auto: method === 'switch' || method === 'saved' ? old?.auto ?? saved : saved,"),
    (("      if (bot.offerXiaomi &&", "        const connect = document.createElement('button')"), """      const card = document.createElement('div')
      card.className = 'savedXiaomi'
      card.append(b)
      if (bot.slot && /^[a-f0-9]{8}$/.test(bot.slot)) {
        const reconnect = document.createElement('button')
        reconnect.disabled = authBusy
        reconnect.innerHTML = icon('refresh-cw')
        reconnect.append(phrase('Переподключить', 'Reconnect'))
        reconnect.onclick = () => blankWeb.reconnect(bot)
        card.append(reconnect)
      }
      if (bot.offerXiaomi && bot.slot && !bot.live && !window.privacyUI?.blocked) {
"""),
    ("        card.append(b, connect)\n        list.append(card)\n      } else list.append(b)",
     """        card.append(connect)
      }
      list.append(card.childElementCount > 1 ? card : b)"""),
])
adapt("fleet.css", [
    ("#botList .savedXiaomi > button:last-child", "#botList .savedXiaomi > button:not(.bot)"),
    ("#botList:has(.bot:only-child)", "#botList:has(> :only-child)"),
    ("#botList .bot:only-child {", "#botList:has(> :only-child) .bot {"),
    ("#botList .bot:only-child .ico {", "#botList:has(> :only-child) .bot .ico {"),
])
for script in ("ease.js", "service.js"):
    adapt(script, [
        ("const t = (ru, en) => (bcLanguage === 'ru' ? ru : en)",
         "const t = (ru, en) => blankWeb.translate(bcLanguage === 'ru' ? ru : en)"),
    ])
adapt("desktop.js", [
    (("  const native = ", "  const dialog = "), "  const send = blankWeb.desktop\n"),
    ("if (n.checked && k !== 'record')", "if (n.checked && k === 'away')"),
    (("  if (native)\n", "  update()\n"), "  blankWeb.dispatch = action\n"),
])
adapt("privacy.js", [
    ("(bcLanguage === 'ru' ? ru : en)", "blankWeb.translate(bcLanguage === 'ru' ? ru : en)"),
    ("if (action && result.blocked) {", """if ((action || changed) && result.blocked) {
        blankWeb.desktop('endVoice')"""),
    ("    get ready() {", """    refresh,
    get cloudAllowed() {
      return stats?.blocked === false
    },
    get ready() {"""),
])

# Two-finger panning uses the same camera offset as Shift-dragging with the mouse.
adapt("atlas.js", [
    ("  new ResizeObserver(() => {\n    const shown = positionFlatRooms()", """  function positionFlatLayers() {
    const shown = positionFlatRooms()"""),
    ("  }).observe(el('viewport'))", "  }\n  new ResizeObserver(positionFlatLayers).observe(el('viewport'))"),
    ("  stageEl.onpointerdown = (e) => {", """  function panBy(x, y, origin = pan) {
    if (following() || window.worldUI?.moving || cam == null || stageEl.clientWidth === 0) return
    const scale = (cam.right - cam.left) / stageEl.clientWidth
    const v = -x * scale
    const w = (-y * scale) / Math.sin(alt)
    pan = [
      origin[0] + v * Math.cos(az) + w * Math.sin(az),
      origin[1] - v * Math.sin(az) + w * Math.cos(az),
    ]
    paint()
  }
  stageEl.onpointerdown = (e) => {"""),
    (("    if (shift) {", "    } else {\n      az = (a - "),
        """    if (shift || (e.pointerType === 'touch' && blankWeb.compact.matches && freeOrbit() === false)) {
      if (shift === false && Math.hypot(e.clientX - x, e.clientY - y) < 4) return
      return panBy(e.clientX - x, e.clientY - y, [px, py])
"""),
    ("    sync,\n", "    sync,\n    panBy,\n    positionFlatLayers,\n"),
])
