# Setting up the calls

Without any setup, calls work between two devices on the same network, and ring in the back-end's open pages. Two free accounts add the rest:

| account | adds |
| --- | --- |
| Cloudflare | calls between two networks, such as a phone away from home |
| Firebase, by Google | ringing on the family's Android phones, even when the app is closed |

For both, the server must be on the internet with HTTPS, as described in [hosting.md](hosting.md). For a trial from a computer at home, `just tunnel` gives the server a temporary address. It needs [cloudflared](https://github.com/cloudflare/cloudflared).

Keep the files and the secret that these accounts give on the server. Never put them in this repository.

## Cloudflare: calls over the internet

1. Open an account on [dash.cloudflare.com](https://dash.cloudflare.com).
2. In the menu, open **Realtime > TURN Server**, and create a TURN key.
3. Copy its ID and its secret at once, because Cloudflare shows the secret only then. The secret starts with `k1`.
4. In the server's `.env`:

   ```sh
   FAMILY_TABLET_RELAY_KEY_ID=…
   FAMILY_TABLET_RELAY_KEY_SECRET=…
   ```

The relay carries a call only when the two sides cannot reach each other. The call is encrypted from one side to the other, so [Cloudflare cannot listen to it](https://developers.cloudflare.com/realtime/turn/faq/). It knows the network addresses of both sides.

**The cost.** The first 1,000 GB of each month are free, then each GB costs $0.05 ([prices](https://developers.cloudflare.com/realtime/pricing/)). An hour with the camera uses about 1 GB. Cloudflare still asks for a payment method, which can be a card or PayPal. It has no spending limit for the relay. Two things help with that:

- The server makes at most 40 relay passwords a day, which is enough for 20 answered calls. Once they are used, the server's log says so, and calls connect only if they can do without the relay.
- A [budget alert](https://developers.cloudflare.com/billing/manage/budget-alerts/) in Cloudflare's billing page sends an email when something costs money. It does not stop the relay.

A relay password works for 3 hours, so a relayed call stops after 3 hours.

## Firebase: ringing on the phones

1. On [console.firebase.google.com](https://console.firebase.google.com), create a project. Google Analytics is not needed, and the free plan is enough.
2. Add an Android app to it, with the package name `app.familytablet`. Download `google-services.json`, and skip the steps that follow.
3. In the project's settings, open **Service accounts**, then **Generate new private key**. Anyone who has this file can send messages to the family's phones, so only the server's user may read it.
4. Put both files on the server, outside this repository, and name them in `.env`:

   ```sh
   FAMILY_TABLET_FIREBASE_ACCOUNT_FILE=/srv/family-tablet/secrets/service-account.json
   FAMILY_TABLET_FIREBASE_APP_FILE=/srv/family-tablet/secrets/google-services.json
   ```

5. Restart the server. If a file is not right, the server stops at once and says why.

Google learns that a call rings on a phone. It also receives the IDs that the server gives to the call and to the tablet. It learns no name, and nothing about the call itself.

## The app for Android phones

The app is not on the Play Store. The family downloads it from the server. The same app works for every family, and holds nothing private.

A [release](hosting.md#install-a-release) includes the app.

**To build it instead**, you need Java 17 or later and the Android SDK. If the build does not find them, set `JAVA_HOME` and `ANDROID_HOME` in `.env`.

```sh
just phone-app-key   # once
just phone-app
```

The first command makes `android/signing.jks` and `android/signing.properties`, which git ignores. **Keep a copy of both.** A phone accepts an update only if the same key signed it. Without the key, everyone must uninstall the app before they can install a new version.

The second command makes `android/app/build/outputs/apk/release/app-release.apk`. The server gives this file to the family. If the server runs on another machine, copy the file there, and set `FAMILY_TABLET_PHONE_APP_FILE` to its path.

The app follows the phone's language. On Android 13 or later, the phone's settings can also give the app a language of its own.

**Install it**, on Android 8.1 or later:

1. Open [the invitation](hosting.md#invite-the-family) on the phone, and choose a password. The page then gives the app. If the person already has an account, sign in to the back-end in the phone's browser instead, and open **Settings**.
2. Download the app and open the file. Android asks once to allow apps from this source. Then touch **Open**.
3. The app shows the server's address. Check it, and touch **Continue**. The app is then signed in.
   - If more than 30 minutes passed since the download, the app still has the address, but asks for the name and the password.
   - If the app does not have the address, go back to the page and touch **Open the app**.
4. Accept each question: notifications, the microphone, running without battery restrictions, and installing its own updates. On some phones, the app also asks for full-screen notifications, which show the call on a locked phone.
5. Touch **I’m ready** and lock the phone. It rings once, 10 seconds later, as a trial.
6. On a Samsung phone, also open the phone's own settings, then **Battery > Background usage limits**, and add the app to the apps that never sleep.
7. Lock the phone, and call from the tablet.

To see the permissions and try the ringing again, open **Settings** in the app and touch **Check that it rings**. **Settings** also shows the version of the app.

**Update it.** Install a new release on the server. To build the app yourself instead, raise `version` in `Cargo.toml`, because the app takes its version from there. Then build the app with the same key, and replace the old file with the new one.

- Once a day, each phone looks for a new version and installs it. The app keeps the address and the account.
- To update a phone at once, open **Settings** in the app and touch **Check for updates**.
- On Android 11 and earlier, and when Android wants a confirmation, the person must accept the update. For the daily update, a notification asks for it.
- **Advanced**, at the end of **Settings**, says whether the app of each phone is up to date, and when the phone last spoke to the server. It also says what to do when a phone is not updated, and lets the family remove a phone that no longer has the app.

A phone stops ringing for the family when its member signs out, or when their password changes. It does not ring without internet, or when it is on silent.

There is no app for the iPhone. An iPhone rings and answers calls only while the back-end is open in its browser.

## When something is wrong

The back-end's home page lists the last calls: which tablet called whom, when each one rang, whether someone answered, how long it lasted and who ended it.

The server's log says more. For each side of a call, it gives the way the sound goes (`direct` or `relay`), over UDP or TCP, and the kinds of address that the side could offer. With the service of [hosting.md](hosting.md#start-with-the-machine), this command shows it:

```sh
journalctl -u family-tablet | grep -i call
```
