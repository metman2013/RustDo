#!/bin/sh
# Builds RustDo's apt repository (served at https://rustdo.app/apt) from the release's
# .deb files, signed with the key in the APT_SIGNING_KEY environment variable (an
# armored private key without a passphrase; its public half is
# assets/apt/rustdo-archive-keyring.gpg).
#
#   tools/build-apt-repo.sh <folder with .deb files> <output folder>
#
# Layout: pool/main/r/rustdo/*.deb, dists/stable/{InRelease,Release,Release.gpg} and
# dists/stable/main/binary-{amd64,arm64}/Packages(.gz). Only the newest version is kept:
# apt only needs that one.
set -eu
DEBS="$1"
OUT="$2"
: "${APT_SIGNING_KEY:?APT_SIGNING_KEY is not set}"

mkdir -p "$OUT/pool/main/r/rustdo"
cp "$DEBS"/*.deb "$OUT/pool/main/r/rustdo/"
cd "$OUT"
for arch in amd64 arm64; do
  d="dists/stable/main/binary-$arch"
  mkdir -p "$d"
  apt-ftparchive --arch "$arch" packages pool > "$d/Packages"
  gzip -9nkf "$d/Packages"
done
# Written elsewhere first: a Release file inside dists/stable would list itself.
REL=$(mktemp)
apt-ftparchive \
  -o APT::FTPArchive::Release::Origin=RustDo \
  -o APT::FTPArchive::Release::Label=RustDo \
  -o APT::FTPArchive::Release::Suite=stable \
  -o APT::FTPArchive::Release::Codename=stable \
  -o APT::FTPArchive::Release::Architectures="amd64 arm64" \
  -o APT::FTPArchive::Release::Components=main \
  -o APT::FTPArchive::Release::Description="RustDo, a fast, private to-do app" \
  release dists/stable > "$REL"
mv "$REL" dists/stable/Release
chmod 644 dists/stable/Release

GNUPGHOME=$(mktemp -d)
export GNUPGHOME
printf '%s\n' "$APT_SIGNING_KEY" | gpg --batch --quiet --import
KEY=$(gpg --batch --list-secret-keys --with-colons | awk -F: '/^fpr:/ { print $10; exit }')
gpg --batch --yes --local-user "$KEY" --digest-algo SHA512 --clearsign -o dists/stable/InRelease dists/stable/Release
gpg --batch --yes --local-user "$KEY" --digest-algo SHA512 -abs -o dists/stable/Release.gpg dists/stable/Release
# The public key, for adding the repository by hand (see docs/linux-updates.md).
gpg --batch --export "$KEY" > rustdo-archive-keyring.gpg
gpg --batch --armor --export "$KEY" > rustdo-archive-keyring.asc
rm -rf "$GNUPGHOME"
echo "apt repository built in $OUT, signed by $KEY:"
find . -type f | sort
