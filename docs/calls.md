# Setting up the calls

Without this page, calls work between two devices on the same network, and ring in the back-end's open pages. Two free accounts add the rest:

| account | adds |
| --- | --- |
| Cloudflare | calls between two networks, such as a phone away from home |
| Firebase, by Google | ringing on the family's Android phones, even when the app is closed |

Both need the server on the internet with HTTPS: see [hosting.md](hosting.md). For a trial from a computer at home, `just tunnel` gives a temporary address.

The files and the secret that they give belong on the server, and never in this repository.

## Cloudflare: calls over the internet

1. Open an account on [dash.cloudflare.com](https://dash.cloudflare.com).
2. In the menu, open **Realtime > TURN Server**, and create a TURN key.
3. Copy its ID and its secret at once: the secret, which starts with `k1`, is shown only then.
4. In the server's `.env`:

   ```sh
   FAMILY_TABLET_RELAY_KEY_ID=…
   FAMILY_TABLET_RELAY_KEY_SECRET=…
   ```

The relay carries a call only when the two sides cannot reach each other. The call is encrypted from one side to the other, so [Cloudflare cannot listen to it](https://developers.cloudflare.com/realtime/turn/faq/). It knows the network addresses of both sides.

**The cost.** The first 1,000 GB of each month are free, then each GB costs $0.05 ([prices](https://developers.cloudflare.com/realtime/pricing/)). An hour with the camera uses about 1 GB. Cloudflare still asks for a way to pay, which can be a card or PayPal, and has no limit to set for the relay. Two things keep the use low:

- The server makes 40 relay passwords a day at most, enough for 20 answered calls, and each works for 3 hours. After that, calls still connect without the relay when they can, and the server's log says that the passwords of the day are used.
- A [budget alert](https://developers.cloudflare.com/billing/manage/budget-alerts/) in Cloudflare's billing page sends an email when something costs money. It warns, and stops nothing.

A relayed call stops after 3 hours, when its password ends.

## Firebase: ringing on the phones

1. On [console.firebase.google.com](https://console.firebase.google.com), create a project. Google Analytics is not needed, and the free plan is enough.
2. Add an Android app to it, with the package name `app.familytablet`. Download `google-services.json`, and skip the steps that follow.
3. In the project's settings, open **Service accounts**, then **Generate new private key**. This file lets its owner send messages to the family's phones: only the server's user may read it.
4. Put both files on the server, outside this repository, and name them in `.env`:

   ```sh
   FAMILY_TABLET_FIREBASE_ACCOUNT_FILE=/srv/family-tablet/secrets/service-account.json
   FAMILY_TABLET_FIREBASE_APP_FILE=/srv/family-tablet/secrets/google-services.json
   ```

5. Start the server again. It says at once when a file is not right.

Google learns that a call rings on a phone, and its number and its tablet's number. It learns no name, and nothing of the call itself.

## The app for Android phones

The app is not on the Play Store: the family gets it as a file. One file works for every family, and holds nothing private.

A [release](hosting.md#install-a-release) has the app, ready for the server to give.

**Or build it.** This needs Java 17 or later and the Android SDK. When their programs are not found, set `JAVA_HOME` and `ANDROID_HOME` in `.env`.

```sh
just phone-app-key   # once
just phone-app
```

The first command makes `android/signing.jks` and `android/signing.properties`, which git ignores. **Keep a copy of both.** A phone accepts an update only with the same key: without it, everyone must uninstall the app first.
The second makes `android/app/build/outputs/apk/release/app-release.apk`. The server gives this file to the family: when it runs on another machine, copy the file there, and set `FAMILY_TABLET_PHONE_APP_FILE` to its path.

The app follows the phone's language. On Android 13 or later, the phone's settings can also give the app a language of its own.

**Install it**, on Android 8.1 or later:

1. Open [the invitation](hosting.md#invite-the-family) on the phone, and choose a password. The page then gives the app. With an account already, sign in to the back-end in the phone's browser instead, and open **Settings**.
2. Download the app and open the file: Android asks to allow apps from this source, once. Then touch **Open**. The app shows the server's address: check it, and touch **Continue**. It is then signed in. After 30 minutes, the app still knows the address, and asks for the name and the password. If it does not know the address, go back to the page and touch **Open the app**.
3. Accept each question: notifications, the microphone, running without battery restrictions, and installing its own updates. On some phones, the app also asks for full-screen notifications, which show the call on a locked phone. At the end, touch **I’m ready** and lock the phone: it rings once, 10 seconds later, as a trial. To see these permissions and try the ringing again, open **Settings** in the app and touch **Check that it rings**. The version of the app is there too.
4. On a Samsung phone, also open the phone's own settings, then **Battery > Background usage limits**, and add the app to the apps that never sleep.
5. Lock the phone, and call from the tablet.

**Update it.** Install a new release on the server, or build the app again with the same key and put the new file in place of the old one. Raise `version` in `Cargo.toml` first: the app takes its version from there. Once a day, each phone takes it and installs it, and keeps the address and the account. To take it at once, open **Settings** in the app and touch **Check for updates**. On Android 11 and earlier, and when Android wants a confirmation, a notification asks for one touch. **Advanced**, at the end of **Settings**, says whether the app of each phone is up to date, and when the phone last spoke to the server. It also says what to do when a phone stays behind, and removes a phone that no longer has the app.

A phone stops ringing for the family when its member signs out, or when their password changes. It does not ring without internet, or when it is on silent.

An iPhone cannot have this app. It answers calls in the back-end, while its page is open.

## When something is wrong

The back-end's home page lists the last calls: which tablet called whom, when each one rang, whether someone answered, how long it lasted and who ended it.

The server's log says more. For each side of a call, it gives the way the sound goes (`direct` or `relay`), over UDP or TCP, and the kinds of address that the side could offer. With the service of [hosting.md](hosting.md):

```sh
journalctl -u family-tablet | grep -i call
```
