#!/bin/bash
set -euo pipefail

GPG_NAME_REAL="${GPG_NAME_REAL:-Aptly Test Repository}"
GPG_NAME_EMAIL="${GPG_NAME_EMAIL:-repo@test.local}"
GPG_OUT_DIR="${GPG_OUT_DIR:-/data/gpg}"

mkdir -p /root/.gnupg "$GPG_OUT_DIR" /data/aptly/public
chmod 700 /root/.gnupg

has_secret_key() {
    gpg --list-secret-keys --with-colons 2>/dev/null | grep -q '^sec:'
}

if ! has_secret_key && [ -f "$GPG_OUT_DIR/private.key" ]; then
    echo "Importing GPG signing key from $GPG_OUT_DIR/private.key..."
    gpg --batch --import "$GPG_OUT_DIR/private.key"
fi

if ! has_secret_key; then
    echo "No signing key found, generating a new GPG key..."
    cat > /tmp/gpg-batch << EOF
Key-Type: RSA
Key-Length: 2048
Name-Real: $GPG_NAME_REAL
Name-Email: $GPG_NAME_EMAIL
Expire-Date: 0
%no-protection
%commit
EOF
    gpg --batch --generate-key /tmp/gpg-batch
    rm -f /tmp/gpg-batch

    gpg --export-secret-keys --armor "$GPG_NAME_EMAIL" > "$GPG_OUT_DIR/private.key"
    chmod 600 "$GPG_OUT_DIR/private.key"
    echo "GPG key generated; private key saved to $GPG_OUT_DIR/private.key"
fi

KEY_ID=$(gpg --list-secret-keys --with-colons | awk -F: '/^sec:/{print $5; exit}')
gpg --export --armor "$KEY_ID" > "$GPG_OUT_DIR/public.key"
chmod 644 "$GPG_OUT_DIR/public.key"
echo "GPG signing key ready (Key ID: $KEY_ID)"
echo "Public key exported to $GPG_OUT_DIR/public.key"

echo "Starting aptly API server on :8080..."
exec aptly api serve -listen=:8080 -config=/etc/aptly.conf