<p align="center">
  <img src="public/icon.png" width="82" alt="">
</p>
<h1 align="center">BlankClean Web</h1>
<p align="center">Control your robot vacuum from a browser on your home network.</p>
<p align="center">
  <a href="README.ru.md">Русский</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#connecting-a-robot">Supported connections</a> ·
  <a href="https://github.com/tbhworld/BlankClean">Desktop project</a>
</p>
<p align="center">
  <img src="https://img.shields.io/badge/BlankClean-1.6.2-2272d5?labelColor=303b4b" alt="BlankClean 1.6.2">
  <img src="https://img.shields.io/badge/Linux-Docker_Compose-2272d5?labelColor=303b4b" alt="Docker Compose on Linux">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-32865d?labelColor=303b4b" alt="MIT license"></a>
</p>

<p align="center">
  <img src="docs/still-en.png" width="100%" alt="Demo map with a kitchen, bedroom and living room, a cleaning route and controls for suction and water flow">
  <br><sub>Demo data from the shared BlankClean interface.</sub>
</p>

Run one server on the same network as your robot. Open it on a phone, tablet or computer to select rooms, follow a cleaning run or check the dock. The desktop app does not need to be running.

| Feature | What you can do |
| --- | --- |
| Maps | Save a shared rotation for 2D, 3D and zones. Select rooms, adjust cleaning settings after drawing a zone and review recorded routes. |
| Cleaning | Choose suction, water level and passes. Manage schedules and quiet hours on supported robots. |
| Dock | Empty the dustbin, wash and dry mop pads, and check supplies. |
| Browser | Use touch gestures, install a home screen shortcut and enable notifications where supported. |
| Privacy | Disable cloud access for the server and keep a reference plan in the current browser. |

## Quick start

Use a **Linux host** with Docker Engine, Docker Compose v2.17 or newer, Git and OpenSSL 3. Compose uses host networking for LAN discovery. Run setup as the user who will manage the service.

[docker-compose.yml](docker-compose.yml) uses `ghcr.io/sharkboy-j/blankcleanweb:latest`. For a private package, first run `docker login ghcr.io` with an account that can read the package. To pin a version, set `BC_IMAGE` in `.env` to the full image name with a tag or digest. `BC_MIN_PASSWORD_LENGTH` sets the minimum length for new passwords and defaults to 15. Existing passwords remain valid.

```sh
git clone https://github.com/Sharkboy-j/BlankCleanWeb.git
cd BlankCleanWeb
sh setup.sh
docker compose pull server
docker compose up -d
docker compose ps
```

By default, open **[https://127.0.0.1:8443](https://127.0.0.1:8443)** on the server. For a phone or another computer, pass the server's private IPv4 address on the first run, for example `sh setup.sh 192.168.1.50`. Open the URL printed by setup. Allow TCP 8443 only from trusted clients.

1. Compare the self-signed certificate's SHA-256 fingerprint with the one printed by setup before entering credentials.
2. Run `cat private/access` in a private terminal on the server. Use the generated key to sign in.
3. Choose **Settings → General → Change password**. Use a unique passphrase of at least 15 characters. Changing it ends all sessions and retires the initial key.
4. Explore **Demo** or select **Add a robot**.

This is a single-household service. Anyone with the password can control all saved robots. Keep the service on a trusted network. Use a VPN for remote access. The controller listens on loopback port 18765 behind the bundled HTTPS proxy.

## Connecting a robot

| Connection | Notes |
| --- | --- |
| Xiaomi Home | Choose your region and scan the QR code. Compatible models offer Auto, Wi-Fi and Cloud modes. Map downloads have a separate switch. |
| IP and token | Local control on compatible miIO models. Xiaomi Home maps require a cloud session. |
| Dreamehome, MOVAhome, TROUVER | Sign in with the service that owns the device. |
| Roborock, ECOVACS HOME, Eufy Clean, Smart Life / Tuya | Available controls depend on the linked model, region and account service. |

If a saved miIO robot stops responding, open **My robots → Reconnect**. Leave the field blank to reconnect automatically. If your router assigned a new IP address, enter it and select **Connect**. The server updates the address only after verifying the robot and reading its status. You can reuse a valid token without entering it again. The name, automatic sign-in preference, map settings and history stay in this browser.

**Xiaomi Home.** Auto checks the home network first and can switch to the cloud if a status read fails. The server does not retry unconfirmed commands. Older connections default to Wi-Fi. Change the mode in **Connection → Control**. X90 commands still use the local network. Local network only disables cloud access for all tabs.

**Maps and devices.** On compatible Dreamehome, MOVAhome and TROUVER 2D maps, tap a room to select it and tap again to deselect. Picking a map point does not move the robot. Favorite points and furniture layouts stay in your browser. Rotate the 3D model and select components in **Device**. Check available controls in **Capabilities**.

**Dreame L50s** supports holding a direction for up to 15 seconds and viewing the robot on the 3D map. Keep it in sight as controls can lag. An L50s Pro Ultra owner reported an unexpected docking route. Until the cause is known, use Dreamehome or the robot’s dock button and supervise its return. [Details](https://github.com/tbhworld/BlankClean/blob/097d2e4ad6652adf5c9283efcd7175d96ed7400b/docs/dreamehome.md).

The experimental **DEERMA X90 Ultra** profile (`deerma.vacuum.a2505`) includes a 3D view of the robot and dock. It supports Xiaomi Home maps, room and zone cleaning, dock controls and obstacle labels with confidence scores when provided. On saved maps, edit carpets, thresholds, virtual walls and restricted areas. During cleaning, the client requests a map about every five seconds. The server covers delayed timers in a hidden tab. Cloud latency can delay updates. A saved browser plan is for viewing only. Live camera video is unavailable.

**X90 Service** supports editing schedules, room types, splitting and merging rooms, and managing saved floors. Service shows saved floors even without a current map. Only a map still stored on the robot can be reloaded. Confirm the floor before deleting or replacing a map. Draw up to five zones for a single clean. The client explains fault codes and can request Xiaomi Home messages, cleaning history, floor previews and firmware availability. Install firmware in Xiaomi Home. Voice pack downloads and diagnostic log uploads require confirmation and are blocked in local-only mode. These controls are experimental.

Keep a tab open for browser notifications, voice commands and the optional AWAY automation. Browser support varies. Treat the AWAY authorization header like a password.

### DEERMA X90 Ultra controls and diagnostics

The dock panel shows the status of each water tank separately. “OK” means the tank reports no problem. The robot does not provide a confirmed fill percentage for either tank.

**Stop** cancels the current dock operation, including hair cutting, washing, drying or emptying the dustbin. When the dock is idle, it stops cleaning. BlankClean checks the robot’s status after the request and warns if the dock still reports an active operation.

Open **Map → Edit map** to merge adjoining rooms or draw a line across a room to split it. The tools appear beside the robot’s map or below it on a phone. Draw carpets, thresholds, virtual walls, no-go zones and no-mop zones on the same plan. Drag the white handles to adjust boundaries. Confirm one operation at a time. The editor stays open while Xiaomi Home updates the map. If the update is delayed, **Refresh map** fetches the map again without resending the edit. Saving requires the current saved Xiaomi Home map and an idle robot.

- **Room settings**. Select a room on the map. Under **Cleaning**, set the mode, suction, water level, passes and route. Switch rooms and save the changes together. If the robot returned incomplete settings, fill in the gaps manually or by room type. Under **Name and type**, save the selected room’s name and icon separately.
- **Cleaning order**. Numbers on the map show the saved order when available. The first tap starts a new sequence. Select all rooms in the order you want and confirm. Tap a room again to remove it and renumber the rest.

Service includes a setup guide, room presets and maintenance tips. Review suggested room settings before saving them. Map style lets you show cleaning order and settings or hide room names, carpets and thresholds, and obstacles. Locking a local plan prevents replacement and deletion only in this client.

BIT is for technicians attending the robot. Wheels, brushes or the pump may start. Calibration requires the service instructions and equipment. Confirm entry and one operation separately. Keep the app open until BIT exits. The app requests exit 20 seconds after the command. Check the robot if the connection drops. A missing result does not indicate success.

Xiaomi Home events are experimental. QR sign-in continues to support polling. If you have authorized Xiaomi OAuth access with event subscriptions, create a private JSON file at `private/xiaomi-events.json` with `did`, `region`, `app_id` and `access_token`. Restrict access to the process owner and reconnect the robot. Never publish this file or substitute the local miIO token. Renew expired credentials in the file. Check subscription status in the history section. Xiaomi Home handles firmware installation and device sharing.

## Updates and backups

Back up `private/`, `storage/`, `tls/` and `.env` together in a protected location. The robot vault needs both `private/vault` and `storage/robots/`. The login hash lives in `storage/password.phc`. Map copies and route history stay in the browser that saved them.

Pull the latest image, update the container and review its startup log. If you pinned a digest in `BC_IMAGE`, update it first.

```sh
docker compose pull server
docker compose up -d
docker compose logs --tail 30 server
```

Sign in again after a restart. To change the bind address or renew the certificate, stop Compose, move `tls/` to a private backup, run `sh setup.sh <server-ip>` and start Compose again. Verify the new fingerprint.

## Development

For a source build, place [Sharkboy-j/BlankClean 1.6.2 · 109ef66](https://github.com/Sharkboy-j/BlankClean/tree/109ef6667d3fdbf2ce9d608d024f9c732ebbd9fe) in `../desktop` or set `BC_DESKTOP` to its source directory. Compose and Cargo read the environment variable or a `BC_DESKTOP=path` line in `.env`. Paths are relative to the web project directory. The second Compose file adds the build context and uses the local image tag `blankclean-web:local`.

```sh
docker compose -f docker-compose.yml -f compose.build.yaml up -d --build
```

- `build.rs` adapts shared Rust commands for Axum. `src/` handles sessions, storage and browser requests.
- `prepare_ui.py` adapts a copy of the desktop UI. `public/` holds browser and touch integrations.
- The image includes CloudBridge and its third-party notices. For offline dependency builds, put vendored crates in `cache/vendor/` and compatible Python wheels in `cache/wheels/`. Leave these directories absent for network builds.

## Credits

An independent web adaptation of [BlankClean by tbhworld](https://github.com/tbhworld/BlankClean). The icon and demo image come from that project. Web source is distributed under the [MIT license](LICENSE). Third-party components retain their own licenses. See the [desktop notices](https://github.com/tbhworld/BlankClean/tree/097d2e4ad6652adf5c9283efcd7175d96ed7400b/licenses), including the CloudBridge distribution terms.
