// Never cache API responses or pages containing robot data.
self.addEventListener('notificationclick', (event) => {
  event.notification.close()
  event.waitUntil((async () => {
    const tabs = await self.clients.matchAll({ type: 'window', includeUncontrolled: true })
    const tab = tabs.find((entry) => new URL(entry.url).origin === self.location.origin)
    if (tab) return tab.focus()
    return self.clients.openWindow('/')
  })())
})
