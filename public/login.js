;(() => {
  const form = document.getElementById('signin')
  const output = form.querySelector('output')
  const button = form.querySelector('button')
  const key = document.getElementById('key')
  const lang = localStorage.getItem('bc.language') || navigator.language
  const ru = /^(ru|be)/i.test(lang)
  if (ru === false) {
    document.documentElement.lang = 'en'
    form.querySelector('p').textContent = 'Robot vacuums on your home network'
    form.querySelector('label').textContent = 'Password or access key'
    button.textContent = 'Sign in'
  }
  if (sessionStorage.getItem('bc.passwordChanged') === 'yes') {
    sessionStorage.removeItem('bc.passwordChanged')
    form.querySelector('p').textContent = ru
      ? 'Пароль изменён. Войдите с новым паролем.'
      : 'Password changed. Sign in with your new password.'
  }
  form.onsubmit = async (event) => {
    event.preventDefault()
    button.disabled = true
    output.textContent = ''
    try {
      const result = await fetch('/login', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', 'X-BlankClean': '1' },
        body: JSON.stringify({ key: key.value }),
      })
      if (result.ok) {
        key.value = ''
        location.replace('/')
        return
      }
      if (result.status === 429)
        output.textContent = ru ? 'Повторите через минуту.' : 'Try again in one minute.'
      else output.textContent = ru ? 'Проверьте пароль или ключ доступа.' : 'Check your password or access key.'
      key.select()
    } catch {
      output.textContent = ru ? 'Нет связи с сервером.' : 'Cannot reach the server.'
    } finally {
      button.disabled = false
    }
  }
})()
