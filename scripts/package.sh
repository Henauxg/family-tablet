#!/bin/bash
# Builds the package that a server installs, in target/package: `just package`.
# It holds the server for Linux on ARM, both pages and the phone app. The tablet's app is beside it.
# Both have the licenses of the libraries that they contain.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
server_target=aarch64-unknown-linux-musl
package_folder=target/package

stop() { echo "$*" >&2; exit 1; }
step() { echo; echo "== $*"; }
native_path() { if command -v cygpath > /dev/null; then cygpath -m "$1"; else echo "$1"; fi; }
sha256() { if command -v sha256sum > /dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }

for tool in dx zig cargo-zigbuild cargo-about; do
    command -v "$tool" > /dev/null || stop "$tool is missing: see \"Release\" in README.md"
done
[ -f android/signing.properties ] || stop "the key that signs the Android apps is missing: see docs/calls.md"
package_id=$(cargo pkgid -p family_tablet_server)
version=${package_id##*[#@]}
name=family-tablet-$version-linux-arm64

# Apart from the usual builds, whose files these flags would replace.
CARGO_TARGET_DIR=$(native_path "$PWD")/target/release-build
export CARGO_TARGET_DIR SQLX_OFFLINE=true
# More jobs at once can fill the memory of a laptop.
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
# Without these, the programs contain paths of the home folder, so the name of its user.
cargo_home=$(native_path "${CARGO_HOME:-$HOME/.cargo}")
toolchain=$(native_path "$(rustc --print sysroot)")
export RUSTFLAGS="--remap-path-prefix=$cargo_home=cargo --remap-path-prefix=$toolchain=rust"

rm -rf "$package_folder" "$CARGO_TARGET_DIR/dx"
mkdir -p "$package_folder/$name"

step "collecting the licenses of the libraries"
problems=$(cargo about generate --workspace --locked --fail -c scripts/license_notices/about.toml \
    -o "$package_folder/$name/LICENSES-SERVER.txt" scripts/license_notices/about.hbs 2>&1) || stop "$problems"
# When cargo-about cannot read a library's license, it only warns, and leaves its notices out.
[[ $problems != *WARN* && $problems != *ERROR* ]] || stop "$problems"
cp "$toolchain/share/doc/rust/COPYRIGHT-library.html" "$package_folder/$name/LICENSES-RUST.html"
# A Gradle that stays in the background would keep memory, and this script's output open.
(cd android && ./gradlew --no-daemon --console=plain checkLicense)
cp android/build/reports/dependency-license/licenses.txt "$package_folder/$name/LICENSES-APPS.txt"
cp android/build/reports/dependency-license/licenses.txt "$package_folder/family-tablet-$version-tablet-licenses.txt"

for page in family_tablet_admin family_tablet_page; do
    step "building $page"
    dx build --release --platform web -p "$page"
    mkdir -p "$package_folder/$name/web/$page/release/web"
    cp -r "$CARGO_TARGET_DIR/dx/$page/release/web/public" "$package_folder/$name/web/$page/release/web/"
done

step "building the server"
cargo zigbuild --release --locked --target "$server_target" -p family_tablet_server
cp "$CARGO_TARGET_DIR/$server_target/release/family_tablet_server" "$package_folder/$name/"
cp LICENSE-MIT LICENSE-APACHE "$package_folder/$name/"

step "building the Android apps"
(cd android && ./gradlew --no-daemon --console=plain :app:assembleRelease :tablet:assembleRelease)
cp android/app/build/outputs/apk/release/app-release.apk "$package_folder/$name/phone-app.apk"
cp android/tablet/build/outputs/apk/release/tablet-release.apk "$package_folder/family-tablet-$version-tablet.apk"

# The pages keep the full path of their images. That of a GitHub machine names nobody.
if [ -z "${CI:-}" ]; then
    # An Android app is a compressed archive: its files are searched too.
    jar=${JAVA_HOME:+$JAVA_HOME/bin/}jar
    opened=$CARGO_TARGET_DIR/opened-apps
    rm -rf "$opened"
    for app in "$package_folder/$name/phone-app.apk" "$package_folder/family-tablet-$version-tablet.apk"; do
        folder=$opened/$(basename "$app")
        mkdir -p "$folder"
        file=$(native_path "$PWD/$app")
        (cd "$folder" && "$jar" -x -f "$file")
    done
    # As a pattern, with both kinds of slash: `grep -F -i` crashes in Git Bash.
    home=$(native_path "$HOME" | sed -e 's/[][\.*^$]/\\&/g' -e 's|/|[/\\]|g')
    found=0
    grep -rqai -e "${home}[/\\]" "$package_folder" "$opened" || found=$?
    [ "$found" != 0 ] || stop "the package contains the path of your home folder: build from a clone outside it"
    [ "$found" = 1 ] || stop "the package could not be searched for the path of your home folder"
fi

step "packing $name"
cd "$package_folder"
# The archive names root as the owner of its files, not the user of this computer.
if tar --version | grep -q GNU; then owner=(--owner=root:0 --group=root:0)
else owner=(--uid 0 --gid 0 --uname root --gname root); fi
# Without the variable, macOS adds files of its own to the archive.
COPYFILE_DISABLE=1 tar -c -z "${owner[@]}" -f "$name.tar.gz" "$name"
rm -rf "$name"
sha256 "$name.tar.gz" > "$name.tar.gz.sha256"
ls -l
