;(() => {
  const language = (ru, en) => (bcLanguage === 'ru' ? ru : en)
  blankWeb.reconnect = (bot) => {
    if (authBusy) return
    const reconnect = document.createElement('dialog')
    reconnect.id = 'webReconnect'
    reconnect.setAttribute('aria-labelledby', 'webReconnectTitle')
    reconnect.innerHTML = `
      <form>
        <div class="modalTitle">
          <h2 id="webReconnectTitle">${language('Переподключение', 'Reconnect')}</h2>
          <button type="button" class="dismiss" aria-label="${language('Закрыть', 'Close')}">${icon('x')}</button>
        </div>
        <p><strong></strong></p>
        <p class="note">${language(
          'Оставьте поле пустым для автоматического подключения. Если адрес изменился, укажите новый IP из настроек роутера. Профиль и настройки сохранятся.',
          'Leave the field blank to reconnect automatically. If the address changed, enter the new IP shown by your router. Your profile and settings will be kept.',
        )}</p>
        <label>${language('IP-адрес робота', 'Robot IP address')}
          <input autocomplete="off" inputmode="decimal" maxlength="15" placeholder="${language('Автоматически', 'Automatic')}">
        </label>
        <output role="status"></output>
        <button type="submit" class="primary">${language('Подключить', 'Connect')}</button>
      </form>`
    reconnect.querySelector('strong').textContent =
      (bot.alias || models[bot.model].name) + ' · ' + bot.unit.slice(-4).toUpperCase()
    const form = reconnect.querySelector('form')
    const address = form.querySelector('input')
    const notice = form.querySelector('output')
    const submit = form.querySelector('[type=submit]')
    const dismiss = form.querySelector('.dismiss')
    dismiss.onclick = () => reconnect.close()
    reconnect.oncancel = (event) => {
      if (submit.disabled) event.preventDefault()
    }
    reconnect.onclose = () => reconnect.remove()
    address.oninput = () => { notice.textContent = '' }
    form.onsubmit = async (event) => {
      event.preventDefault()
      if (authBusy || submit.disabled) return
      submit.disabled = dismiss.disabled = address.disabled = true
      submit.textContent = language('Подключаю…', 'Connecting…')
      notice.textContent = $('#fleetMsg').textContent = ''
      try {
        await pair('saved', 0, address.value.replaceAll(',', '.'), false, bot.slot)
        if ($('#fleetPanel').open === false) return reconnect.close()
        notice.textContent = $('#fleetMsg').textContent
      } finally {
        submit.disabled = dismiss.disabled = address.disabled = false
        submit.textContent = language('Повторить', 'Retry')
      }
    }
    document.body.append(reconnect)
    reconnect.showModal()
  }
  const details = $('#macPanel details')
  const title = document.createElement('summary')
  title.textContent = language('Как передать сигнал с телефона', 'Send a signal from your phone')
  const help = document.createElement('p')
  help.textContent = language(
    'Для автоматизации отправьте POST на адрес ниже с указанным заголовком Authorization. Ключ действует для выбранного робота до выключения опции или перезагрузки вкладки. Сигнал действует 30 секунд.',
    'Send a POST with the Authorization header below. This key is for the current robot until disabled or the page is reloaded. Signals expire in 30 seconds.',
  )
  const endpoint = document.createElement('p')
  endpoint.textContent = location.origin + '/away'
  endpoint.style.userSelect = 'text'
  const copy = document.createElement('button')
  copy.textContent = language('Скопировать заголовок', 'Copy header')
  copy.disabled = true
  let key = ''
  copy.onclick = async () => {
    if (key === '') return
    const header = 'Authorization: Bearer ' + key
    try {
      await navigator.clipboard.writeText(header)
      $('#macMsg').textContent = language('Заголовок скопирован', 'Header copied')
    } catch {
      window.prompt(language('Скопируйте заголовок', 'Copy header'), header)
    }
  }
  details.replaceChildren(title, help, endpoint, copy)
  let pending = Promise.resolve()
  let generation = 0
  blankWeb.away = (enabled) => {
    const ticket = ++generation
    key = ''
    copy.disabled = true
    pending = pending.then(async () => {
      const result = await invoke('away_key', { enabled, unit: data.unit })
      if (ticket !== generation || enabled === false) return
      key = result
      copy.disabled = false
    }).catch(() => {
      $('#macMsg').textContent = language('Не удалось изменить настройку AWAY.', 'Unable to change AWAY.')
    })
  }
  const logout = document.createElement('button')
  logout.textContent = language('Выйти из веб-версии', 'Sign out of BlankClean Web')
  logout.onclick = async () => {
    if (busy || armed || authBusy) return toast(language('Дождитесь окончания операции.', 'Finish the current action first.'))
    try {
      await blankWeb.logout()
    } catch {
      $('#macMsg').textContent = language('Нет связи с сервером.', 'Server is unreachable.')
    }
  }
  const change = document.createElement('button')
  change.textContent = language('Сменить пароль', 'Change password')
  $('#generalPane').append(change, logout)
  const dialog = document.createElement('dialog')
  dialog.id = 'webPassword'
  dialog.setAttribute('aria-labelledby', 'webPasswordTitle')
  const minimum = blankWeb.minPasswordLength
  const rules = language(
    `От ${minimum} до 128 символов. Пробелы учитываются.`,
    `Use ${minimum} to 128 characters. Spaces count.`,
  )
  dialog.innerHTML = `
    <form method="post">
      <div class="modalTitle">
        <h2 id="webPasswordTitle">${change.textContent}</h2>
        <button class="dismiss" type="button" aria-label="${language('Закрыть', 'Close')}">${icon('x')}</button>
      </div>
      <p class="note">${language(
        'После смены пароля потребуется войти заново на всех устройствах. Подключения к роботам сохранятся.',
        'You will need to sign in again on every device. Saved robot connections will be kept.',
      )}</p>
      <label>${language('Текущий пароль или ключ доступа', 'Current password or access key')}
        <input type="password" name="current" autocomplete="current-password" maxlength="128" required autofocus>
      </label>
      <label>${language('Новый пароль', 'New password')}
        <input type="password" name="password" autocomplete="new-password" maxlength="128" aria-describedby="webPasswordRules" required>
      </label>
      <div id="webPasswordRules" class="note">${rules}</div>
      <label>${language('Повторите новый пароль', 'Confirm new password')}
        <input type="password" name="repeat" autocomplete="new-password" maxlength="128" required>
      </label>
      <output role="alert"></output>
      <button type="submit" class="primary">${language('Сохранить пароль', 'Save password')}</button>
    </form>`
  document.body.append(dialog)
  const form = dialog.querySelector('form')
  const notice = form.querySelector('output')
  const dismiss = form.querySelector('.dismiss')
  const save = form.querySelector('[type=submit]')
  const current = form.elements.namedItem('current')
  const password = form.elements.namedItem('password')
  const repeat = form.elements.namedItem('repeat')
  change.onclick = () => dialog.showModal()
  dismiss.onclick = () => dialog.close()
  dialog.oncancel = (event) => {
    if (save.disabled) event.preventDefault()
  }
  dialog.onclose = () => {
    form.reset()
    notice.textContent = ''
  }
  form.oninput = () => { notice.textContent = '' }
  form.onsubmit = async (event) => {
    event.preventDefault()
    if (save.disabled) return
    if (Array.from(password.value).length < minimum) {
      notice.textContent = rules
      return password.focus()
    }
    if (password.value !== repeat.value) {
      notice.textContent = language('Пароли не совпадают.', 'Passwords do not match.')
      return repeat.select()
    }
    notice.textContent = ''
    save.disabled = dismiss.disabled = true
    for (const input of [current, password, repeat]) input.readOnly = true
    try {
      const status = await blankWeb.changePassword(current.value, password.value)
      if (status === 200 || status === 401) return form.reset()
      if (status === 403) {
        notice.textContent = language('Неверный текущий пароль.', 'Incorrect current password.')
        current.value = ''
        current.focus()
      } else if (status === 400) notice.textContent = rules
      else if (status === 409) notice.textContent = language('Выберите другой пароль.', 'Choose a different password.')
      else if (status === 429) notice.textContent = language('Повторите через минуту.', 'Try again in one minute.')
      else notice.textContent = language('Не удалось сохранить пароль.', 'Could not save your password.')
    } catch {
      notice.textContent = language('Нет связи с сервером.', 'Server is unreachable.')
    } finally {
      save.disabled = dismiss.disabled = false
      for (const input of [current, password, repeat]) input.readOnly = false
    }
  }
  let waiting = false
  async function heartbeat() {
    if (waiting) return
    waiting = true
    const epoch = version
    try {
      const response = await invoke('heartbeat')
      if (response.away && epoch === version && key && $('#away').checked) blankWeb.dispatch('away')
      if (typeof response.blocked === 'boolean' && privacyUI.blocked !== response.blocked) privacyUI.refresh()
      if (demo === false && armed && response.remote === false && busy === false) {
        armed = false
        update()
        poll()
      }
    } catch {
      if (armed) toast(language('Связь прервана. Проверьте остановку робота.', 'Connection lost. Check the robot has stopped.'))
    } finally {
      waiting = false
    }
  }
  setInterval(heartbeat, 10000)
  window.addEventListener('focus', heartbeat)
})()
