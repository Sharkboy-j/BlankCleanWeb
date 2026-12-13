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
])
adapt("app.js", [
    (("const invoke = ", "const command = "), "const invoke = blankWeb.invoke\n"),
    ("!window.__TAURI__?.core", "fleet.bots.size === 0"),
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
])
adapt("ease.js", [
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
    ("  stageEl.onpointerdown = (e) => {", """  function panBy(x, y, origin = pan) {
    if (mode === 'zone' || following() || window.worldUI?.moving || cam == null || stageEl.clientWidth === 0) return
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
    (("    if (shift) {", "    } else {\n      az = a - "),
        "    if (shift) {\n      return panBy(e.clientX - x, e.clientY - y, [px, py])\n"),
    ("  stageEl.onpointercancel = () => {", """  stageEl.onpointercancel = () => {
    if (mode === 'zone' && start) {
      box = null
      dispose(zoneMesh)
      zoneMesh = null
      el('zoneConfirm').hidden = true
      el('sendZone').disabled = true
      paint()
    }"""),
    ("    sync,\n", "    sync,\n    panBy,\n"),
])
