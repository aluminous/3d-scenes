#!/usr/bin/env python3
"""Gives a signed bundle to the internal testers on Google Play. Used by .github/workflows/android.yml.

play.py PACKAGE FILE.aab NOTES.txt

The testers get it at once, in the place of what they have. As long as Google counts the app as a draft itself, it takes only drafts from
here: then this leaves one, for someone to roll out by hand in Play Console. Running it again with the same bundle does no harm.
Needs $PLAY_TOKEN, an access token for https://www.googleapis.com/auth/androidpublisher.
"""
import hashlib, json, os, sys, urllib.error, urllib.request
from pathlib import Path

HOST = 'https://androidpublisher.googleapis.com'
TRACK = 'internal'
LANGUAGE = 'en-US'
LONGEST = 500 # characters that Play takes as release notes
ONLY_DRAFTS = 'draft app' # in what Play says when it takes only drafts: "Only releases with status draft may be created on draft app."


def call(method, path, body=None, kind='application/json', unless=None):
    """Asks Play for something and gives its answer. If Play refuses, ends the script with what it says, or gives None if that has "unless" in it."""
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
        why = error.read().decode(errors='replace')
        if unless and unless in why:
            return None
        sys.exit(f'Play refused {method} {path}: {error.code}\n{why}')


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
    release = {'versionCodes': [version], 'releaseNotes': [{'language': LANGUAGE, 'text': notes}]}

    def put(status, beside, unless=None):
        track = {'track': TRACK, 'releases': [{'status': status, **release}, *beside]}
        return call('PUT', f'{edit}/tracks/{TRACK}', track, unless=unless) is not None and call('POST', f'{edit}:commit', unless=unless) is not None

    if put('completed', [], ONLY_DRAFTS):
        print(f'{version} is with the internal testers.')
    else:
        put('draft', others)
        print(f'{version} is a draft for the internal testers: Google takes only drafts until the app itself is published. Roll it out in Play Console.')


if __name__ == '__main__':
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    main(*sys.argv[1:])
