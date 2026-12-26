# Security policy

## Report a vulnerability

Do not open a public issue. Write a [private report](https://github.com/Henauxg/family-tablet/security/advisories/new) instead. You can also find it in the repository's **Security** tab, under **Report a vulnerability**.

Say in the report:

- which version has the problem
- what someone can do with it
- the steps to reproduce it

Test on a server of your own, with made-up data. Do not send real messages, photos, addresses, passwords or codes.

There is no guaranteed response time.

## Supported versions

Only the [latest release](https://github.com/Henauxg/family-tablet/releases/latest) gets security fixes. To get a fix, install the new release on your server. The phone app then updates from the server. The tablet's app needs [an update by hand](docs/tablet.md#update-the-app).

## What the server protects

[docs/architecture.md](docs/architecture.md#security) describes who can access what, and how the server protects it.
