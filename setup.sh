#!/bin/sh
set -eu
cd "$(dirname "$0")"
umask 077
mkdir -p storage private tls
chmod 700 storage private tls
if [ "$#" -gt 1 ]; then
    echo 'Usage: sh setup.sh [server-ipv4]' >&2
    exit 1
fi
address=${1:-127.0.0.1}
if [ -f tls/address ]; then
    saved=$(cat tls/address)
    address=${1:-$saved}
    if [ "$address" != "$saved" ]; then
        echo 'Move the tls directory to a private backup before changing the server IP.' >&2
        exit 1
    fi
fi
case "$address" in
    ''|*[!0-9.]*) echo 'Expected an IPv4 address.' >&2; exit 1 ;;
esac
if ! printf '%s\n' "$address" | awk -F '[.]' '
    NF != 4 { exit 1 }
    {
        for (i = 1; i <= 4; i++)
            if ($i !~ /^(0|[1-9][0-9]?[0-9]?)$/ || $i > 255) exit 1
        if ($0 == "127.0.0.1" || $1 == 10 || ($1 == 192 && $2 == 168) ||
            ($1 == 172 && $2 >= 16 && $2 <= 31)) exit 0
        exit 1
    }'; then
    echo 'Use 127.0.0.1 or the private IPv4 address of the server.' >&2
    exit 1
fi
if [ ! -f private/access ]; then openssl rand -hex 20 > private/access; fi
if [ ! -f private/vault ]; then
    if [ -d storage/robots ]; then
        echo 'Restore private/vault from your backup.' >&2
        exit 1
    fi
    openssl rand 32 > private/vault
fi
if [ ! -f tls/server.crt ] && [ ! -f tls/server.key ]; then
    openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes \
        -days 365 -subj "/CN=$address" -addext "subjectAltName=IP:$address" \
        -addext 'basicConstraints=critical,CA:FALSE' -addext 'extendedKeyUsage=serverAuth' \
        -keyout tls/server.key -out tls/server.crt
elif [ ! -s tls/server.crt ] || [ ! -s tls/server.key ]; then
    echo 'Restore the certificate and key together or move tls to a private backup.' >&2
    exit 1
fi
if ! openssl x509 -in tls/server.crt -noout -checkip "$address" | grep -q 'does match certificate'; then
    echo 'The certificate does not cover this IP. Check tls/server.crt.' >&2
    exit 1
fi
printf '%s\n' "$address" > tls/address
printf 'listen %s:8443 ssl;\n' "$address" > tls/listen.conf
if [ ! -f .env ]; then printf 'BC_UID=%s\nBC_GID=%s\n' "$(id -u)" "$(id -g)" > .env; fi
openssl x509 -in tls/server.crt -noout -fingerprint -sha256
printf 'BlankClean Web: https://%s:8443/\n' "$address"
