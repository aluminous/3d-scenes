#!/usr/bin/env python3
"""Puts a signed bundle on Google Play as a draft for the internal testers. Used by .github/workflows/android.yml.

play.py PACKAGE FILE.aab NOTES.txt

Testers get nothing from this: a draft is rolled out by hand in Play Console. It takes the place of a draft that is there already, and
what the testers have now stays as it is. Running it again with the same bundle does no harm.
Needs $PLAY_TOKEN, an access token for https://www.googleapis.com/auth/androidpublisher.
"""
import hashlib, json, os, sys, urllib.error, urllib.request
from pathlib import Path

HOST = 'https://androidpublisher.googleapis.com'
TRACK = 'internal'
LANGUAGE = 'en-US'
LONGEST = 500 # characters that Play takes as release notes


def call(method, path, body=None, kind='application/json'):
    """Asks Play for something and gives its answer. Ends the script with what Play says if it refuses."""
    if body is not None and not isinstance(body, bytes):
        body = json.dumps(body).encode()
    request = urllib.request.Request(HOST + path, data=body, method=method)
    request.add_header('Authorization', 'Bearer ' + os.environ['PLAY_TOKEN'])
    if body is not None:
        request.add_header('Content-Type', kind)
    try:
        with urllib.request.urlopen(request, timeout=300) as answer:
            return json.loads(answer.read() or b'{}')
    except urllib.error.HTTPError as error:
        sys.exit(f'Play refused {method} {path}: {error.code}\n{error.read().decode(errors="replace")}')


def main(package, bundle, notes):
    data = Path(bundle).read_bytes()
    notes = Path(notes).read_text().strip()
    if not 0 < len(notes) <= LONGEST:
        sys.exit(f'The release notes have {len(notes)} characters. Play takes 1 to {LONGEST}.')

    # everything happens in an "edit", and counts only once that is committed
    app = f'/androidpublisher/v3/applications/{package}/edits'
    edit = f'{app}/{call("POST", app, {})["id"]}'

    there = {b['sha256']: b['versionCode'] for b in call('GET', f'{edit}/bundles').get('bundles', [])}
    version = there.get(hashlib.sha256(data).hexdigest())
    if version is None:
        version = call('POST', f'/upload{edit}/bundles?uploadType=media', data, 'application/octet-stream')['versionCode']
    version = str(version)

    # Play takes the list as a whole: a release that is left out is gone from the track
    others = [r for r in call('GET', f'{edit}/tracks/{TRACK}').get('releases', []) if r['status'] != 'draft']
    if any(version in r.get('versionCodes', []) for r in others):
        print(f'{version} is with the testers already. Nothing to do.')
        return
    draft = {'status': 'draft', 'versionCodes': [version], 'releaseNotes': [{'language': LANGUAGE, 'text': notes}]}
    call('PUT', f'{edit}/tracks/{TRACK}', {'track': TRACK, 'releases': [draft, *others]})
    call('POST', f'{edit}:commit')
    print(f'{version} is a draft for the internal testers. Roll it out in Play Console.')


if __name__ == '__main__':
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    main(*sys.argv[1:])
