;(() => {
  const { compact } = blankWeb
  const options = document.querySelector('aside .config')
  const trigger = document.createElement('button')
  trigger.id = 'webMode'
  trigger.type = 'button'
  trigger.textContent = bcLanguage === 'ru' ? 'Режим' : 'Mode'
  trigger.setAttribute('aria-haspopup', 'dialog')
  document.querySelector('.vacButtons').prepend(trigger)

  // Move the existing panel to preserve its settings and command handlers.
  const sheet = document.createElement('dialog')
  sheet.id = 'webCleanOptions'
  sheet.setAttribute('aria-labelledby', 'webModeTitle')
  const title = document.createElement('div')
  title.className = 'modalTitle'
  const heading = document.createElement('h2')
  heading.id = 'webModeTitle'
  heading.textContent = bcLanguage === 'ru' ? 'Настройки уборки' : 'Cleaning settings'
  const close = document.createElement('button')
  close.type = 'button'
  close.className = 'dismiss'
  close.setAttribute('aria-label', bcLanguage === 'ru' ? 'Закрыть' : 'Close')
  close.innerHTML = icon('x')
  close.onclick = () => sheet.close()
  title.append(heading, close)
  sheet.append(title)
  document.body.append(sheet)
  trigger.onclick = () => {
    sheet.append(options)
    sheet.showModal()
  }
  sheet.onclose = () => document.getElementById('station').before(options)
  compact.addEventListener('change', () => {
    if (sheet.open) sheet.close()
  })

  for (const button of document.querySelectorAll('#nav button, #connect, #roomLab, #managePlan')) {
    if (button.hasAttribute('aria-label') === false) button.setAttribute('aria-label', button.textContent.trim())
  }
  const main = document.querySelector('main')
  let previous = document.body.dataset.screen
  new MutationObserver(() => {
    const currentScreen = document.body.dataset.screen
    if (previous !== currentScreen) {
      main.scrollTop = 0
      previous = currentScreen
    }
  }).observe(document.body, { attributes: true, attributeFilter: ['data-screen'] })

  // Первый палец использует обычное перетаскивание. Второй отменяет рисование зоны.
  for (const surface of document.querySelectorAll('#arena, #viewport')) {
    const flat = surface.id === 'viewport'
    const fingers = new Map()
    let previousPair
    let multiple = false
    let ignoreClick = false
    let pinchStart
    // Перехватываем на родителе до обработчика выбора точки на самой карте.
    surface.parentElement.addEventListener('click', (event) => {
      if ((ignoreClick || (flat && moved)) && event.detail > 0 && surface.contains(event.target)) {
        event.stopImmediatePropagation()
        event.preventDefault()
      }
    }, true)
    const geometry = () => {
      const [a, b] = fingers.values()
      return {
        x: (a.clientX + b.clientX) / 2,
        y: (a.clientY + b.clientY) / 2,
        distance: Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY),
      }
    }
    surface.addEventListener('pointerdown', (event) => {
      // После замены кадра или ухода в фон браузер может не прислать pointerup.
      if (event.pointerType === 'touch' && event.isPrimary) {
        fingers.clear()
        multiple = false
      }
      if (fingers.size === 0) {
        ignoreClick = false
        if (flat) moved = false
      }
      if (event.pointerType !== 'touch') return
      fingers.set(event.pointerId, event)
      if (fingers.size === 1 && multiple === false) {
        if (flat && event.target.tagName === 'IMG') surface.setPointerCapture(event.pointerId)
        return
      }
      event.stopImmediatePropagation()
      for (const id of fingers.keys()) surface.setPointerCapture(id)
      surface.onpointercancel()
      multiple = ignoreClick = true
      previousPair = fingers.size === 2 ? geometry() : null
      pinchStart = previousPair?.distance
    }, true)
    surface.addEventListener('pointermove', (event) => {
      const previous = fingers.get(event.pointerId)
      if (previous == null) return
      fingers.set(event.pointerId, event)
      if (multiple === false) return
      event.stopImmediatePropagation()
      if (fingers.size === 1) {
        const x = event.clientX - previous.clientX
        const y = event.clientY - previous.clientY
        if (flat) panFlatTo(dx + x, dy + y)
        else atlas.panBy(x, y)
        return
      }
      if (fingers.size !== 2 || previousPair == null) return
      const next = geometry()
      // Небольшое изменение расстояния при параллельном движении пальцев не меняет масштаб.
      const distance = pinchStart ?? previousPair.distance
      let scale = 1
      if (atlas.editing === false && distance > 0 &&
          (pinchStart == null || Math.abs(next.distance - distance) >= 6)) {
        scale = next.distance / distance
        pinchStart = null
      }
      const x = next.x - previousPair.x
      const y = next.y - previousPair.y
      if (flat) {
        if (scale === 1) panFlatTo(dx + x, dy + y)
        else setZoom(zoom * scale, { from: previousPair, to: next })
      } else {
        if (scale !== 1) setZoom(zoom * scale)
        atlas.panBy(x, y)
      }
      previousPair = next
    }, true)
    const release = (event) => {
      if (fingers.delete(event.pointerId) === false || multiple === false) return
      event.stopImmediatePropagation()
      previousPair = fingers.size === 2 ? geometry() : null
      pinchStart = previousPair?.distance
      if (fingers.size === 0) multiple = false
    }
    surface.addEventListener('pointerup', release, true)
    surface.addEventListener('pointercancel', release, true)
    surface.addEventListener('lostpointercapture', (event) => {
      if (event.target === surface) release(event)
    })
  }
})()
