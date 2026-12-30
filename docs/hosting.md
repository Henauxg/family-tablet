# Hosting

The server is one program with a folder of data. It needs a machine that runs programs all the time, such as a virtual server, and an address of its own, such as `famille.example`. Hosting that only takes files or PHP is not enough.

## Install a release

Each [release](https://github.com/Henauxg/family-tablet/releases) has an archive for Linux on ARM, and its checksum. It also has the tablet's app, with the licenses of its libraries: see [tablet.md](tablet.md). The archive has one folder:

- `family_tablet_server`: the server. It needs nothing else from the system. Make it executable with `chmod +x`, because an archive made on Windows does not keep that permission.
- `web`: the pages. Set `FAMILY_TABLET_WEB_FOLDER` to the path of this folder.
- `phone-app.apk`: the app that the family downloads. Set `FAMILY_TABLET_PHONE_APP_FILE` to the path of this file.
- `LICENSE-MIT` and `LICENSE-APACHE`: the licenses of the project.
- `LICENSES-SERVER.txt` and `LICENSES-RUST.html`: the licenses of the libraries in the server and the pages.
- `LICENSES-APPS.txt`: the licenses of the libraries in the Android apps.

When a new version starts, it updates the database. [Copy the data](#back-up) before you start it, so that you can go back to the old version.

## Build

To run the server on another system, build it on that machine or on one like it. In a new clone, first run the two commands that the [README](../README.md#run) gives for it. Then run:

```sh
just setup
just pages
cargo build --release -p family_tablet_server
```

The server needs `target/release/family_tablet_server` and the `target/dx` folder. Its settings are the variables in the [README](../README.md#run).

## Start with the machine

On Linux with systemd, write `/etc/systemd/system/family-tablet.service`:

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

This example runs a server that was built in `/srv/family-tablet`. With a release, use the path of the archive's `family_tablet_server` in `ExecStart`, and in the commands below.

`.env` holds secrets. Only the service's user may read it.

Start the server, now and each time the machine starts:

```sh
sudo systemctl enable --now family-tablet
```

## Invite the family

Set `FAMILY_TABLET_PUBLIC_URL` in `.env` to the address that the family opens, such as `https://famille.example`. Then run this command, with the same settings and from the same folder as the server:

```sh
set -a; . ./.env; set +a
target/release/family_tablet_server invite Paul --contact
```

It prints a link to send to Paul. The link works once, for 6 hours. The command also prints the time when the link ends, in the server's time zone. With `--contact`, the tablet can call Paul once Paul has chosen a password.

- **A forgotten password:** run `invite Paul` again. The old password works until the new one is chosen.
- **A link sent to the wrong person:** run `remove-member Paul`. This cancels the link, and removes the account if there is one. To keep the account, run `invite Paul` again instead, because only the last link works.

`add-member` and `set-password` do not make a link. They ask for a password on the command line.

## HTTPS

Phones and tablets give the microphone to pages on HTTPS only. To provide HTTPS, put a reverse proxy in front of the server. The proxy must pass on WebSockets, and the `Host` header without a change.

[Caddy](https://caddyserver.com) does both by default, and gets the certificate by itself:

```
famille.example {
    reverse_proxy 127.0.0.1:3000
}
```

With nginx, add this to the `server` block that has the certificate:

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

`FAMILY_TABLET_DATA_FOLDER` holds everything that cannot be made again. Stop the server before you copy this folder. Otherwise, a change can be missing from the copy.
