#!/usr/bin/env bash
# Publish the Kotlin SDK to Maven Central, through the portal's upload API.
#
#   tools/publish-maven.sh VERSION           upload, release, wait for the result
#   tools/publish-maven.sh VERSION --check   upload, validate, then drop it
#
# Needs MAVEN_CENTRAL_TOKEN (the portal's base64 user token) and
# ORG_GRADLE_PROJECT_signingKey (an armoured private key).
set -euo pipefail

version="$1"
mode="${2:-}"
api=https://central.sonatype.com/api/v1/publisher
cd "$(dirname "$0")/../sdks/kotlin"

call() { curl -sS --fail-with-body -H "Authorization: Bearer ${MAVEN_CENTRAL_TOKEN}" "$@"; }

if call "${api}/published?namespace=sh.mcpd&name=mcpd-kotlin&version=${version}" | grep -q '"published":true'; then
  echo "Maven Central already has ${version}"
  exit 0
fi

rm -rf build/staging build/bundle.zip
gradle publishMavenPublicationToStagingRepository --no-daemon
if ! ls "build/staging/sh/mcpd/mcpd-kotlin/${version}/"*.jar.asc >/dev/null 2>&1; then
  echo "the artefacts of ${version} are not signed: is ORG_GRADLE_PROJECT_signingKey set?" >&2
  exit 1
fi
(cd build/staging && find . -name 'maven-metadata*' -delete && zip -qr ../bundle.zip sh)

type=AUTOMATIC
[ "$mode" = --check ] && type=USER_MANAGED
id="$(call -F bundle=@build/bundle.zip "${api}/upload?name=mcpd-kotlin-${version}&publishingType=${type}")"
echo "deployment ${id}"

for _ in $(seq 1 120); do
  status="$(call -X POST "${api}/status?id=${id}")"
  state="$(jq -r .deploymentState <<<"$status")"
  echo "$state"
  case "$state" in
    PUBLISHED) exit 0 ;;
    FAILED)
      jq . <<<"$status" >&2
      exit 1
      ;;
    VALIDATED)
      if [ "$mode" = --check ]; then
        call -X DELETE "${api}/deployment/${id}"
        exit 0
      fi
      ;;
  esac
  sleep 15
done
echo "still not published after 30 minutes; see https://central.sonatype.com/publishing/deployments" >&2
exit 1
