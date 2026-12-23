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

## Let GitHub build the releases

Once this repository is public. `just release` keeps working from any computer: a GitHub Actions workflow, started by hand, runs the same command on a Linux machine. It must not start by itself on a version tag, because `just release` makes that tag.

Before the repository becomes public, look through its history and its releases for personal details.
