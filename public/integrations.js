;(() => {
  const web = window.blankWeb
  const recognition = window.SpeechRecognition || window.webkitSpeechRecognition
  const widgetStyle = new URL('integrations.css', document.currentScript.src).href
  const text = (ru, en) => (bcLanguage === 'ru' ? ru : en)
  const message = (ru, en) => (document.getElementById('macMsg').textContent = text(ru, en))

  const progress = document.createElement('div')
  progress.id = 'commandProgress'
  progress.setAttribute('role', 'status')
  const advanced = document.getElementById('advancedPanel')
  web.commandProgress = () => {
    let label = ''
    if (busy && markings.saving === false && window.pilot?.stepping !== true)
      label = text('Выполняю команду…', 'Running command…')
    else if (awaiting) label = text('Проверяю состояние робота…', 'Checking robot status…')
    else if (markings.quickSaving) label = text('Жду новую карту…', 'Waiting for updated map…')
    if (label === '') {
      progress.remove()
      return
    }
    const host = advanced.open ? advanced : document.body
    if (progress.parentNode !== host) host.append(progress)
    if (progress.textContent !== label) progress.textContent = label
  }
  advanced.addEventListener('close', web.commandProgress)

  web.translate = (label) => {
    if (label.includes('Shortcuts/BlankClean.txt'))
      return text(
        'Пока вкладка открыта, любой, у кого есть секретный ключ, сможет запустить уборку всей квартиры без подтверждения, если робот на базе. При отключении ключ перестанет действовать.',
        'While this tab is open, anyone with the secret key can start a whole-home clean without confirmation when the robot is docked. Turning this off revokes the key.',
      )
    if (macOS === false) label = label.replaceAll('⌘C', 'Ctrl+C')
    return label
      .replaceAll('Разблокируйте системное хранилище', 'Проверьте доступ к хранилищу сервера')
      .replaceAll('в Связке ключей Mac', 'на сервере')
      .replaceAll('в Связке ключей', 'на сервере')
      .replaceAll('к Связке ключей', 'к хранилищу сервера')
      .replaceAll('Из Связки ключей', 'Сохранённый вход')
      .replaceAll('из Связки ключей', 'с сервера')
      .replaceAll('в системном хранилище', 'на сервере')
      .replaceAll('В хранилище ОС', 'На сервере')
      .replaceAll('доступ к локальной сети в macOS', 'доступ сервера к домашней сети')
      .replaceAll('в macOS', 'в настройках браузера')
      .replaceAll('на Mac', 'в браузере')
      .replaceAll('на этом Mac', 'в этом браузере')
      .replaceAll('План с Mac', 'Локальный план')
      .replaceAll('план с Mac', 'локальный план')
      .replaceAll('с Mac', 'из браузера')
      .replaceAll('на этом компьютере', 'в этом браузере')
      .replaceAll('на компьютере', 'в браузере')
      .replaceAll('На компьютере', 'В браузере')
      .replaceAll('Компьютер и робот', 'Сервер и робот')
      .replaceAll('робот и компьютер', 'робот и сервер')
      .replaceAll('Подключите компьютер', 'Подключите сервер')
      .replaceAll('до закрытия приложения', 'до закрытия вкладки')
      .replaceAll('с запуска приложения', 'с запуска сервера')
      .replaceAll('Unlock the system vault', 'Check access to the server vault')
      .replaceAll('the system keychain', 'the server vault')
      .replaceAll('the system vault', 'the server vault')
      .replaceAll('System vault', 'Server vault')
      .replaceAll('on this computer', 'in this browser')
      .replaceAll('on your computer', 'in this browser')
      .replaceAll('On this computer', 'In this browser')
      .replaceAll('Both devices must', 'The server and robot must')
      .replaceAll('both devices have internet access', 'the server and robot have internet access')
      .replaceAll('same network for both devices', 'same network for the server and robot')
      .replaceAll('your computer', 'the server')
      .replaceAll('until you quit the app', 'until you close this tab')
      .replaceAll('in macOS', 'in your browser')
  }

  web.setupIntegrations = () => {
    document.querySelector('#macPanel h2').textContent = 'BlankClean · Web'
    document.querySelector('#languageResult + p').textContent = text(
      'Виджет и уведомления работают, пока эта вкладка открыта. На телефоне браузер может приостановить её в фоне.',
      'Keep this tab open for the widget and notifications. Mobile browsers may suspend background tabs.',
    )
    document.getElementById('voice').disabled = recognition == null
    document.getElementById('voiceInfo').textContent = recognition
      ? text(
          'Скажите «Начать уборку», «Пауза», «На базу» или «Карта». Браузер может отправлять речь на распознавание в облако. Для управления потребуется подтверждение.',
          'Say “Start cleaning”, “Pause”, “Dock” or “Map”. Your browser may use a cloud service for speech recognition. Robot commands require confirmation.',
        )
      : text('Браузер не поддерживает распознавание речи.', 'Speech recognition is unavailable in this browser.')
  }

  let speech, timeout
  function stopVoice() {
    clearTimeout(timeout)
    const previous = speech
    speech = null
    previous?.abort()
  }
  function listen() {
    stopVoice()
    const listener = new recognition()
    listener.lang = bcLocale
    // Keep speech recognition on device when the cloud privacy setting is unknown.
    if (privacyUI.cloudAllowed === false) {
      if (('processLocally' in listener) === false)
        return message('Локальное распознавание недоступно.', 'On-device speech recognition is unavailable.')
      listener.processLocally = true
    }
    speech = listener
    listener.onstart = () => {
      if (speech !== listener) return
      web.dispatch('listening')
      timeout = setTimeout(() => listener.stop(), 5000)
    }
    listener.onresult = (event) => {
      if (speech !== listener) return
      const result = event.results[event.resultIndex]
      if (result?.isFinal !== true) return
      stopVoice()
      web.dispatch('heard:' + result[0].transcript)
    }
    listener.onerror = () => {
      if (speech !== listener) return
      stopVoice()
      message(
        'Проверьте доступ к микрофону и поддержку выбранного языка.',
        'Check microphone access and support for the selected language.',
      )
    }
    listener.onend = () => {
      if (speech !== listener) return
      clearTimeout(timeout)
      speech = null
      message('Команда не распознана. Попробуйте ещё раз.', 'Command not recognized. Try again.')
    }
    listener.start()
  }
  async function allowNotices() {
    const allowed = await window.Notification?.requestPermission()
    if (allowed !== 'granted') web.dispatch('denied')
  }
  async function notify(body) {
    if (window.Notification?.permission !== 'granted') return toast(body)
    const registration = await navigator.serviceWorker?.getRegistration()
    const options = { body, icon: '/mark.png' }
    if (registration?.active) return registration.showNotification('BlankClean', options)
    const notification = new Notification('BlankClean', options)
    notification.onclick = () => {
      window.focus()
      notification.close()
    }
  }

  let widget, status
  function paint() {
    if (widget == null || widget.closed || status == null) return
    const doc = widget.document
    doc.documentElement.dataset.scheme = document.documentElement.dataset.scheme
    doc.querySelector('strong').textContent = status.short
    doc.querySelector('span').textContent = status.detail
    doc.querySelector('strong').title = status.name
    doc.querySelector('button').textContent = status.playing
      ? tr('Пауза')
      : data.status === 5 ? tr('Продолжить') : text('Уборка', 'Clean')
    for (const button of doc.querySelectorAll('button')) button.disabled = status.live === false
  }
  function closeWidget() {
    widget?.close()
    widget = null
  }
  async function toggleWidget() {
    if (widget && widget.closed === false) return closeWidget()
    const popup = window.documentPictureInPicture
      ? await documentPictureInPicture.requestWindow({ width: 340, height: 165 })
      : window.open('', '_blank', 'popup,width=340,height=165')
    if (popup == null) return message('Разрешите всплывающие окна.', 'Allow pop-ups to open the widget.')
    if (popup.opener) popup.opener = null
    const doc = popup.document
    doc.title = 'BlankClean'
    doc.documentElement.lang = bcLanguage
    for (const href of [new URL('app.css', document.baseURI).href, widgetStyle]) {
      const css = doc.createElement('link')
      css.rel = 'stylesheet'
      css.href = href
      doc.head.append(css)
    }
    doc.body.className = 'blankWidget'
    const logo = doc.createElement('img')
    logo.alt = 'BlankClean'
    logo.src = new URL('mark.png', document.baseURI).href
    doc.body.append(logo, doc.createElement('strong'), doc.createElement('span'))
    for (const [command, label] of [['toggle', 'Уборка'], ['home', 'На базу'], ['map', 'Карта']]) {
      const button = doc.createElement('button')
      button.textContent = tr(label)
      button.onclick = () => {
        window.focus()
        web.dispatch(command)
      }
      doc.body.append(button)
    }
    popup.addEventListener('pagehide', () => {
      if (popup === widget) widget = null
    })
    document.getElementById('macPanel').close()
    widget = popup
    paint()
  }
  new MutationObserver(paint).observe(document.documentElement, { attributeFilter: ['data-scheme'] })
  window.addEventListener('pagehide', () => {
    stopVoice()
    closeWidget()
  })
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) stopVoice()
  })

  web.desktop = (kind, body, details) => {
    switch (kind) {
      case 'state':
        status = { name: body, ...details }
        paint()
        break
      case 'voice':
        try {
          listen()
        } catch {
          stopVoice()
          message('Не удалось включить микрофон.', 'Could not start the microphone.')
        }
        break
      case 'endVoice':
        stopVoice()
        break
      case 'alerts':
        if (body === 'on') allowNotices().catch(() => web.dispatch('denied'))
        break
      case 'notice':
        notify(body).catch(() => toast(body))
        break
      case 'widget':
        toggleWidget().catch(() => message('Не удалось открыть виджет.', 'Could not open the widget.'))
        break
      case 'away':
        web.away?.(body === 'on')
        break
    }
  }
})()
