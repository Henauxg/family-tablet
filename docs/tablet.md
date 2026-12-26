# Setting up the tablet

The tablet runs a small Android app, which shows the server's tablet page and nothing else. The server must be on the internet with HTTPS, as described in [hosting.md](hosting.md).

## Choose a tablet

- **Android 14 or later**, and still updated by its maker. The app installs from Android 9, and was tried on Android 14 and 16.
- **On a Samsung tablet, One UI 8.5 or later.** Samsung says that a locked app can still be put in a window on One UI 8.0. The app refuses windows, but this was not tried on a Samsung tablet.
- **Android System WebView, updated by the Play Store.** It draws the page and carries the calls. Avoid tablets without Google's apps.
- **It must accept a device owner.** Tablets with plain Android do, and some brands block it. To be sure, try [step 4](#lock-it) before you go further with the tablet's setup.
- **What it does when power comes back.** Most tablets with an empty battery charge, and stay off until someone presses the button. The app cannot change that. A battery that lasts through usual power cuts is enough in most homes.
- **A charge limit**, often called "battery protection", as the tablet stays plugged in.
- **A good loudspeaker, microphone and front camera.** Only a real call shows it.

## Get the app

A [release](hosting.md#install-a-release) has it: `family-tablet-<version>-tablet.apk`.

To build it instead, you need the same tools and the same key as for [the phone app](calls.md#the-app-for-android-phones):

```sh
just phone-app-key   # once, for both apps
just tablet-app
```

This makes `android/tablet/build/outputs/apk/release/tablet-release.apk`, to use in place of the file below.

## Install it

This needs a computer with `adb`, from the Android SDK, and a USB cable.

1. Erase the tablet, or take it new. In Android's setup, connect the Wi-Fi, and **add no account and no screen lock**. Android refuses an owner once there is an account, the maker's own included, such as a Samsung account. A PIN would stop the tablet after each restart.
2. Install every update of Android, until there is none left, and turn on the charge limit in the battery settings.

   Then choose **the three buttons at the bottom of the screen**, not the gestures: **Display > Navigation bar > Buttons** on a Samsung tablet, **System > Gestures > Navigation mode** on most others. With the gestures, a swipe from the bottom of the locked page brings a bar of apps over the call button, and it stays there. Its apps do not open, but its list of apps can cover the whole page. The buttons do not show on the page.
3. Open **Settings > About tablet**, touch **Build number** seven times, and turn on **USB debugging** in **Developer options**. Then plug the tablet into the computer, accept its question, and install the app with its permissions:

   ```sh
   adb install -g family-tablet-<version>-tablet.apk
   adb shell settings put secure immersive_mode_confirmations confirmed
   ```

   The second line tells Android that its message about the full screen was read. Otherwise, it can cover the page after a restart, until someone touches its button.

4. <a id="lock-it"></a>Make the app the tablet's owner, which lets it lock the tablet:

   ```sh
   adb shell dpm set-device-owner app.familytablet.tablet/.AdminReceiver
   ```

   If Android answers that there are already some accounts, look under **Settings > Accounts** and remove them all. Just after a start, Android can say so even without any account. In that case, wait a minute and try again.
5. Open the app, named "Family Screen". Type the server's address when it asks, then the code that the back-end gives under **Settings**.
6. Test the tablet:
   - Restart it. The page must come back by itself.
   - Swipe up from the bottom of the screen. Nothing must come over the page.
   - Place a call, and turn the camera on from the back-end.
7. Take [the way out](#the-way-out), open Android's settings, add a Google account so that the Play Store updates Android System WebView, and turn USB debugging off.

**If step 4 fails**, the app still works, with less protection:

- Set the tablet's screen lock to **None** in Android's settings.
- Open the app, and accept the microphone and the camera with **While using the app**. Android also explains once how to leave a full screen. Touch the button of this message.
- Take [the way out](#the-way-out), and choose "Family Screen" as the home app. It then starts with the tablet.
- A swipe can still show the notifications and the other apps.

## Choose the tablet's language

In the back-end, open **Settings** and choose the **Tablet language**. Every tablet of the server changes at once. With "Automatic", the page uses the first language of the tablet's own list that is among the five, or else English. If Android's settings give the app a language of its own, the page uses that one.

A new server starts with "Automatic". A server that had members before this setting existed starts with French.

The app's own screens, such as the way out, follow the same choice. If the family uses the way out or the address form during a change, it gets the new language once it is closed. Version 0.2.7 of the app and the older ones always show these screens in French. To change that, [update the app](#update-the-app).

## The way out

The way out lets the family leave the page, to change the Wi-Fi or another setting of the tablet:

1. Touch the top left corner of the screen **seven times, within five seconds**.
2. Type the word **family**. The app also takes **famille**, **Familie**, **familia** and **famiglia**, whatever its language, in capitals or not.
3. Choose **Open Android settings**.

To lock the tablet again, go back to the home screen, or restart it.

The page shows nothing in that corner, and a touch elsewhere starts the count again. The word is not a secret, and the back-end shows it under **Settings**. It only stops someone who opens the way out by accident. The screen closes by itself a minute after the last touch.

The way out can also change the server's address. That form closes by itself five minutes after the last touch, and the address then stays as it was.

## The buttons

During the lock, the tablet's buttons do nothing:

- **Volume:** no change and no panel, so that nobody makes the calls silent by accident.
- **Power, a short press:** the screen comes back on after a few seconds, and a call goes on.
- **Power, a long press:** no menu. To turn the tablet off, take the way out first.

**No app can block a very long press.** After about ten seconds on the power button, the tablet itself restarts or turns off. This also helps when the tablet no longer answers. After a restart, the page comes back by itself. If the tablet is off, press the power button to start it.

The tablet's start menu can still do a factory reset. Use it only if nothing else works.

## Undo the lock

In the way out, **Remove the lock** makes the tablet an ordinary one, and keeps what is on it. Then uninstall the app as usual. Erasing the tablet does the same.

To lock it again, first remove all the accounts or erase the tablet, because Android refuses an owner once there is an account.

## Update the app

Take the file of the new release, turn USB debugging on through the way out, and run `adb install -r` with the new file. The page comes back by itself, still connected. The back-end says whether the app is up to date: open **Settings**, then **Advanced**.

The page itself needs no update. It comes from the server, and the app loads it again each night at 4 o'clock.

## Try a change to the app

```sh
just try-tablet-app
```

This starts an emulator with Android 16 and a server with made-up data, sets the tablet up as above, and tries:

- a restart without the server
- the gestures and the buttons
- the way out and the address form, also before Android opens the app's data
- a change of the language, in Android's settings and in the back-end
- a call that nobody answers, and one that a browser answers
- an error from the proxy in front of the server
- an update

Run it before a release that changes the app. It is not part of `just check`, because it takes several minutes. It needs 3.5 GB of free memory, and refuses to start with less. At the end, it stops everything that it started. If something fails, `target/try-tablet-app/failures` has a picture of the screen and Android's log.

It needs what [builds the app](#get-the-app), Python 3.11 or later, and two more parts of the Android SDK (`arm64-v8a` in place of `x86_64` on an ARM computer):

```sh
sdkmanager emulator "system-images;android-36;google_apis_tablet;x86_64"
```

The second call needs Chrome or Edge. Without them, nobody answers it, and the trial says so.

- **To try a few steps only**, name them: `just try-tablet-app calls update`. The setup, the restart and the removal always run. `just try-tablet-app --help` lists the steps.
- **To use a real tablet**, prepare it as in steps 1 to 3 of [the installation](#install-it), without the app. Plug it in, and run `just try-tablet-app --device`. The trial restarts the tablet, and removes the app at the end. It does not check the sound, so also listen to a real call.

## What the app does

- It loads the page again when it fails, is blank, or stops. Without internet, it shows the page that it kept, with the clock and the last messages.
- It gives the microphone and the camera to the family's server only, and never asks during a call.
- It sets the sound of each call to the loudest.
