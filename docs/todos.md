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

## Put both Android apps in the release

Before the first release, and after the tablet's app. `just release` builds the server, the pages and both apps into one package, so that the back-end offers the phone app of its own version.

- **One app for every family:** it holds no address. After the download, the person goes back to the back-end's settings and touches "Ouvrir l'application", which gives the app the address of the server. The app says which server it is about to use, because any page can hold such a link.
- **The version of each app** comes from `Cargo.toml`, and always grows: Android refuses an older one.
- **The key** that signs the apps is needed to make a release. A phone that has an app signed with another key cannot update it.

## Let GitHub build the releases

Once this repository is public. `just release` keeps working from any computer: a GitHub Actions workflow, started by hand, runs the same command on a Linux machine. It must not start by itself on a version tag, because `just release` makes that tag.

Before the repository becomes public, look through its history and its releases for personal details.

## Offer other languages than French

The tablet, the back-end and both Android apps speak French only, and their texts are in the code. To settle first:

- **Who chooses:** the family chooses the tablet's language in the back-end. The back-end and the phone app follow the browser or the phone.
- **Where the texts go:** one file per language, checked as the code compiles, so that no text is missing in one of them.
- **More than words:** the dates and the parts of the day (`crates/screen/src/french.rs`), the word that opens the way out of the tablet's app, and the length of each text on a screen in large letters.
