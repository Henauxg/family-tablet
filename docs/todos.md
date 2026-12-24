# To do

Decided, and not started. [ideas.md](ideas.md) holds what is not decided.

## Ask for a second factor at sign-in

A stolen password is enough to sign in today. To settle first:

- **What it is:** a passkey (the phone's or the computer's own unlock), or a code from an app. A passkey also resists fake sign-in pages, and may replace the password altogether.
- **What happens to a lost phone:** the command line that makes the accounts can reset it.
- **The Android app:** whether a passkey works in it, as it is the back-end in a web view.

## Try the tablet's app on a real tablet

It was tried on an emulator only. The loudspeaker, the microphone's reach and the echo are the first things to check, then a day without power.

## Send real screenshots of the tablet

At each change and every minute, the tablet's app sends the server a picture of its screen, and the back-end shows it. It shows a problem that the report cannot, such as a blank page. To settle first: how long the server keeps them, and what a call shows.

## Let the tablet's app update itself

As the phone app does: the server has the new file, and the app compares and installs it. A device owner may install without a question. Until then, an update needs a computer and a USB cable.

## Lock the tablet again when the family forgets

A family member who opens Android's settings goes back with the home button, and the tablet locks. If they leave the tablet there, it stays unlocked. The app could come back in front when the screen goes dark.

## Check which key signs a release

A build without the key stops. A build with another key does not, and the installed apps would refuse the update. `just package` can compare the fingerprint of the certificate with one written in this repository.

## Let GitHub build the releases

Once this repository is public. `just release` keeps working from any computer: a GitHub Actions workflow, started by hand, runs the same command on a Linux machine. It must not start by itself on a version tag, because `just release` makes that tag.

Before the repository becomes public, look through its history and its releases for personal details.

## Let GitHub try the tablet's app on emulators

Also once this repository is public, and only when someone starts it. A GitHub Actions workflow sets the app up on an Android emulator, restarts it with and without the server, updates it, places a call and takes the way out. The scripts that do it today are not in the repository: they need a rewrite first. A real tablet stays needed for the sound and for what its maker changed.

## Offer other languages than French

The tablet, the back-end and both Android apps speak French only, and their texts are in the code. To settle first:

- **Who chooses:** the family chooses the tablet's language in the back-end. The back-end and the phone app follow the browser or the phone.
- **Where the texts go:** one file per language, checked as the code compiles, so that no text is missing in one of them.
- **More than words:** the dates and the parts of the day (`crates/screen/src/french.rs`), the word that opens the way out of the tablet's app, and the length of each text on a screen in large letters.
