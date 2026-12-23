# To do

Decided, and not started. [ideas.md](ideas.md) holds what is not decided.

## Ask for a second factor at sign-in

A stolen password is enough to sign in today. To settle first:

- **What it is:** a passkey (the phone's or the computer's own unlock), or a code from an app. A passkey also resists fake sign-in pages, and may replace the password altogether.
- **What happens to a lost phone:** the command line that makes the accounts can reset it.
- **The Android app:** whether a passkey works in it, as it is the back-end in a web view.

## Build the app for the tablet

A small Android app around the tablet page. It keeps the screen on that page, starts again after a power cut, and holds the permissions for the microphone and the camera.

- **The camera:** the page turns it on only when the browser says that it is allowed for good. A web view may never say so: the app may have to tell the page itself.
- **Until then:** a browser that allows the camera for one time only, as Firefox can, leaves it off during calls.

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
