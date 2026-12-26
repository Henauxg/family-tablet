# Hosting

The server is one program with a folder of data. It needs a machine that runs programs all the time, such as a virtual server, and an address of its own, such as `famille.example`. Hosting that only takes files or PHP is not enough.

## Install a release

Each [release](https://github.com/Henauxg/family-tablet/releases) has an archive for Linux on ARM, and its checksum. It also has the tablet's app, with the licenses of its libraries: see [tablet.md](tablet.md). The archive has one folder:

- `family_tablet_server`: the server. It needs nothing else from the system. Make it executable with `chmod +x`: an archive made on Windows does not say that it is.
- `web`: the pages. `FAMILY_TABLET_WEB_FOLDER` gives their place.
- `phone-app.apk`: the app that the family downloads. `FAMILY_TABLET_PHONE_APP_FILE` gives its place.
- `LICENSE-MIT` and `LICENSE-APACHE`: the licenses of the project.
- `LICENSES-SERVER.txt` and `LICENSES-RUST.html`: the licenses of the libraries in the server and the pages.
- `LICENSES-APPS.txt`: the licenses of the libraries in the Android apps.

The database updates itself when the new version starts: copy it first, to be able to go back.

## Build

For another system, on the machine itself or on one like it:

```sh
just setup
just pages
cargo build --release -p family_tablet_server
```

The server needs `target/release/family_tablet_server` and the `target/dx` folder. Its settings are the variables in the [README](../README.md#run).

## Start with the machine

On Linux with systemd, `/etc/systemd/system/family-tablet.service`:

```ini
[Unit]
After=network-online.target
Wants=network-online.target

[Service]
User=family-tablet
WorkingDirectory=/srv/family-tablet
EnvironmentFile=/srv/family-tablet/.env
ExecStart=/srv/family-tablet/target/release/family_tablet_server
Restart=always

[Install]
WantedBy=multi-user.target
```

`.env` holds secrets: only that user may read it.

## Invite the family

Set `FAMILY_TABLET_PUBLIC_URL` in `.env` to the address that the family opens, such as `https://famille.example`. Then, with the same settings and from the same folder:

```sh
set -a; . ./.env; set +a
target/release/family_tablet_server invite Paul --contact
```

It prints a link to send to Paul, which works once, for 6 hours. The time it gives is that of the server's time zone. With `--contact`, the tablet can call Paul once the password is chosen.

- **A forgotten password:** run `invite Paul` again. The old password works until the new one is chosen.
- **A link sent to the wrong person:** `remove-member Paul` cancels it, and removes the account if there is one. To keep the account, run `invite Paul` again: only the last link works.

`add-member` and `set-password` still ask for a password on the command line.

## HTTPS

Phones and tablets give the microphone to pages on HTTPS only. A reverse proxy in front of the server provides it, and must pass on the `Host` header unchanged, and WebSockets.

With [Caddy](https://caddyserver.com), which does both and gets the certificate by itself:

```
famille.example {
    reverse_proxy 127.0.0.1:3000
}
```

With nginx, in the `server` block that has the certificate:

```nginx
client_max_body_size 40m;
location / {
    proxy_pass http://127.0.0.1:3000;
    proxy_http_version 1.1;
    proxy_set_header Host $host;
    proxy_set_header Upgrade $http_upgrade;
    proxy_set_header Connection "upgrade";
}
```

`https://famille.example/health` answers `ok` when all is well.

## Back up

`FAMILY_TABLET_DATA_FOLDER` holds everything that cannot be made again. Stop the server before copying it, or a change can be missing from the copy.
