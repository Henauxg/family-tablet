# To do

This page lists what is decided and not started. [ideas.md](ideas.md) lists what is not decided.

## Ask for a second factor at sign-in

A stolen password is enough to sign in today. To settle first:

- **What it is:** a passkey (the phone's or the computer's own unlock), or a code from an app. A passkey also resists fake sign-in pages, and may replace the password altogether.
- **What happens to a lost phone:** the command line that makes the accounts can reset it.
- **The Android app:** whether a passkey works in it, as it is the back-end in a web view.

## Try the tablet's app on a real tablet

It was tried on an emulator only. The loudspeaker, the microphone's reach and the echo are the first things to check, then a day without power.

## Send real screenshots of the tablet

At each change and every minute, the tablet's app would send the server a picture of its screen, and the back-end would show it. The picture can show a problem that the report cannot, such as a blank page. To settle first: how long the server keeps them, and what a call shows.

## Let the tablet's app update itself

The tablet's app would do it as the phone app does. The server has the new file, and the app compares its own file with it and installs the new one. A device owner may install without a question. Until then, an update needs a computer and a USB cable.

## Lock the tablet again when the family forgets

A family member who opens Android's settings goes back with the home button, and the tablet locks. If they leave the tablet there, it stays unlocked. The app could come back in front when the screen goes dark.

## Keep one copy of the tablet's screen before the first restart

After the installation, the home button opens the app's screen a second time, beside the one opened from its icon. Both stay connected to the server until a restart, which the installation asks for. The app could close the first one when it starts as the home screen. `just try-tablet-app` can then check it before its restart.

## Check which key signs a release

A build without the key stops. A build with another key does not, and the installed apps would refuse the update. `just package` can compare the fingerprint of the certificate with one written in this repository.

## Let GitHub build the releases

This can start once the repository is public. A GitHub Actions workflow, started by hand, runs `just release` on a Linux machine. The command keeps working from any computer. The workflow must not start by itself on a version tag, because `just release` makes that tag. The apps need the same signing key as today, kept as a GitHub secret. With another key, the phones and the tablet refuse the update.

## Let GitHub try the tablet's app on emulators

This can also start once the repository is public. A GitHub Actions workflow, started by hand only, runs `just try-tablet-app` on a Linux machine and keeps its `failures` folder. The sound, and what the tablet's maker changed in Android, still need a test on a real tablet.
