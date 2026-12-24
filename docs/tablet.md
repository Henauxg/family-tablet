# Setting up the tablet

The tablet runs a small Android app, which shows the server's tablet page and nothing else. It needs the server on the internet with HTTPS: see [hosting.md](hosting.md).

## Choose a tablet

- **Android 14 or later**, and still updated by its maker. The app installs from Android 9, and was tried on Android 14 and 16.
- **On a Samsung tablet, One UI 8.5 or later.** Samsung says that a locked app can still be put in a window on One UI 8.0. The app refuses windows, but this was not tried on a Samsung tablet.
- **Android System WebView, updated by the Play Store.** It draws the page and carries the calls. Avoid tablets without Google's apps.
- **It must accept a device owner.** Tablets with plain Android do, and some brands block it. The only sure way to know is to try [step 4](#lock-it) before the tablet's setup goes further.
- **What it does when power comes back.** Most tablets with an empty battery charge, and stay off until someone presses the button. The app cannot change that. A battery that lasts through usual power cuts is enough in most homes.
- **A charge limit**, often called "battery protection", as the tablet stays plugged in.
- **A good loudspeaker, microphone and front camera.** Only a real call shows it.

## Get the app

A [release](hosting.md#install-a-release) has it: `family-tablet-<version>-tablet.apk`.

To build it, as for [the phone app](calls.md#the-app-for-android-phones), with the same key:

```sh
just phone-app-key   # once, for both apps
just tablet-app
```

This makes `android/tablet/build/outputs/apk/release/tablet-release.apk`, to use in place of the file below.

## Install it

This needs a computer with `adb`, from the Android SDK, and a USB cable.

1. Erase the tablet, or take it new. In Android's setup, connect the Wi-Fi, and **add no account and no screen lock**. Android refuses an owner once there is an account, the maker's own included, such as a Samsung account. A PIN would stop the tablet after each restart.
2. Install every update of Android, until there is none left, and turn on the charge limit in the battery settings.
3. Open **Settings > About tablet**, touch **Build number** seven times, and turn on **USB debugging** in **Developer options**. Then plug the tablet into the computer, accept its question, and install the app with its permissions:

   ```sh
   adb install -g family-tablet-<version>-tablet.apk
   ```

4. <a id="lock-it"></a>Make the app the tablet's owner, which lets it lock the tablet:

   ```sh
   adb shell dpm set-device-owner app.familytablet.tablet/.AdminReceiver
   ```

   If Android answers that there are already some accounts, look under **Settings > Accounts** and remove them all. Just after a start, it can say so without any account: wait a minute, and try again.
5. Open the app, named "Tablette". Type the server's address when it asks, then the code that the back-end gives under **Réglages**.
6. Restart the tablet: the page must come back by itself. Then place a call, and turn the camera on from the back-end.
7. Take [the way out](#the-way-out), open Android's settings, add a Google account so that the Play Store updates Android System WebView, and turn USB debugging off.

**Without the owner.** When step 4 fails, the app still works, with less protection:

- Set the tablet's screen lock to **None** in Android's settings.
- Open the app, and accept the microphone and the camera with **While using the app**. Android also explains once how to leave a full screen: touch its button.
- Take [the way out](#the-way-out), and choose "Tablette" as the home app. It then starts with the tablet.
- A swipe can still show the notifications and the other apps.

## The way out

For the family, to change the Wi-Fi or anything else:

1. Touch the top left corner of the screen **seven times, within five seconds**.
2. Type the word **famille**.
3. Choose **Ouvrir les réglages d'Android**.

To lock the tablet again, go back to the home screen, or restart it.

Nothing is in that corner to touch, and touches elsewhere start the count again. The word is not a secret, so nobody can forget it: it only stops someone who touches everything. The screen closes by itself after a minute.

The way out also changes the server's address. That form closes by itself after five minutes, and the address stays as it was.

## The buttons

During the lock, the tablet's buttons do nothing:

- **Volume:** no change and no panel, so that nobody makes the calls silent by accident.
- **Power, a short press:** the screen comes back on after a few seconds, and a call goes on.
- **Power, a long press:** no menu. To turn the tablet off, take the way out first.

**No app can block one thing:** holding the power button for about ten seconds, which makes the tablet itself restart or turn off. After a restart, the page comes back by itself. When the tablet is off, press the power button to start it. This also helps when the tablet no longer answers. A factory reset from the tablet's start menu stays possible too: it is the family's last resort.

## Undo the lock

In the way out, **Enlever le verrouillage** makes the tablet an ordinary one, and keeps what is on it. Then uninstall the app as usual. Erasing the tablet does the same.

To lock it again, Android wants a tablet without any account: remove the accounts, or erase it.

## Update the app

Take the file of the new release, turn USB debugging on through the way out, and run `adb install -r` with the new file. The page comes back by itself, still connected.

The page itself needs no update: it comes from the server, and the app loads it again each night at 4 o'clock.

## What the app does

- It loads the page again when it fails, is blank, or stops. Without internet, it shows the page that it kept, with the clock and the last messages.
- It gives the microphone and the camera to the family's server only, and never asks during a call.
- It sets the sound of each call to the loudest.
