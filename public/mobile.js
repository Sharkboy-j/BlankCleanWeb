;(() => {
  const compact = matchMedia('(max-width: 880px)')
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

  // The original canvas handles one finger. A second finger cancels zone selection.
  for (const surface of document.querySelectorAll('#arena, #viewport')) {
    const fingers = new Map()
    let previousPair
    let multiple = false
    let ignoreClick = false
    // Перехватываем на родителе до обработчика выбора точки на самой карте.
    surface.parentElement.addEventListener('click', (event) => {
      if (ignoreClick && event.detail > 0 && surface.contains(event.target)) {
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
      if (fingers.size === 0) ignoreClick = false
      if (event.pointerType !== 'touch') return
      fingers.set(event.pointerId, event)
      if (fingers.size === 1 && event.isPrimary && multiple === false) return
      event.stopImmediatePropagation()
      surface.setPointerCapture(event.pointerId)
      surface.onpointercancel()
      multiple = ignoreClick = true
      previousPair = fingers.size === 2 ? geometry() : null
    }, true)
    surface.addEventListener('pointermove', (event) => {
      if (fingers.has(event.pointerId) === false) return
      fingers.set(event.pointerId, event)
      if (multiple === false) return
      event.stopImmediatePropagation()
      if (fingers.size !== 2 || previousPair == null) return
      const next = geometry()
      if (atlas.editing === false && previousPair.distance > 0) setZoom(zoom * next.distance / previousPair.distance)
      const shiftX = next.x - previousPair.x
      const shiftY = next.y - previousPair.y
      if (surface.id === 'arena') atlas.panBy(shiftX, shiftY)
      else if (zoom > 1) {
        const limitX = (surface.clientWidth * (zoom - 0.7)) / 2
        const limitY = (surface.clientHeight * (zoom - 0.7)) / 2
        dx = Math.max(-limitX, Math.min(limitX, dx + shiftX))
        dy = Math.max(-limitY, Math.min(limitY, dy + shiftY))
        transform()
      }
      previousPair = next
    }, true)
    const release = (event) => {
      if (fingers.delete(event.pointerId) === false || multiple === false) return
      event.stopImmediatePropagation()
      previousPair = null
      if (fingers.size === 0) multiple = false
    }
    surface.addEventListener('pointerup', release, true)
    surface.addEventListener('pointercancel', release, true)
    surface.addEventListener('lostpointercapture', (event) => {
      if (event.target === surface) release(event)
    })
  }
})()
