"""Exercise the actual Actions shell steps with a disposable DEB and a local gh stub."""
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

import yaml

workflows = Path(__file__).resolve().parents[1] / '.github/workflows'
ci = yaml.safe_load((workflows / 'ci.yml').read_text())['jobs']['build']['steps']
release = yaml.safe_load((workflows / 'release.yml').read_text())['jobs']['draft']['steps']
package = next(step['run'] for step in ci if step['name'].startswith('Build and verify'))
validate = next(step['run'] for step in ci if step['name'].startswith('Validate the existing tag'))
check_version = next(step['run'] for step in ci if step['name'].startswith('Check the release tag'))
checkout = next(step for step in ci if step['name'] == 'Check out the source')
assert "format('refs/tags/{0}', inputs.release_tag)" in checkout['with']['ref']
assert 'librsvg2-common' in next(s['run'] for s in ci if s['name'].startswith('Install build'))
publish, verify = [step['run'] for step in release if 'run' in step]
assert 'dist/v*.md' in ci[-1]['with']['path']
assert release[-1]['if'] == "steps.publish.outputs.stable == 'true'"

def exercise(tag, notes, channel, corrupt=False, manual=False):
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        version = tag[1:].replace('-rc.', '~rc.')
        deb = 'island-notch_' + version + '_amd64.deb'
        env = dict(PATH='/usr/bin:/bin', GITHUB_REPOSITORY='owner/repo',
                   RELEASE_TAG=tag, GITHUB_REF_TYPE='branch' if manual else 'tag',
                   GITHUB_REF_NAME='main' if manual else tag, GITHUB_OUTPUT=str(root / 'out'))

        def step(script, success=True):
            result = subprocess.run(['/bin/bash', '-eo', 'pipefail', '-c', script],
                                    cwd=root, env=env, capture_output=True, text=True, timeout=10)
            assert (result.returncode == 0) == success, (tag, notes, result.stderr)

        (root / 'scripts').mkdir()
        (root / 'pkg/DEBIAN').mkdir(parents=True)
        (root / 'pkg/DEBIAN/control').write_text(
            'Package: island-notch\nVersion: ' + version + '\nArchitecture: amd64\n'
            'Maintainer: Local Test <test@example.invalid>\nDescription: Offline fixture\n')
        (root / 'scripts/package.sh').write_text(
            f'mkdir dist\ndpkg-deb --build --root-owner-group pkg dist/{deb}\n')
        if notes is not None:
            folder = 'release-previews' if '-rc.' in tag else 'release-notes'
            path = root / '.github' / folder / (tag + '.md')
            path.parent.mkdir(parents=True)
            path.write_text(f'{tag} {deb}' if notes == 'valid' else notes)
        if manual:
            env['GITHUB_REF'] = 'refs/heads/main'
            step(validate)
            for invalid in ('main', 'v8.12.3-rc.1', 'v8.12', 'v8.12.3/../main', ''):
                env['RELEASE_TAG'] = invalid
                step(validate, False)
            env['RELEASE_TAG'] = tag
            env['GITHUB_REF'] = 'refs/heads/other'
            step(validate, False)
            env['GITHUB_REF'] = 'refs/heads/main'
            # Test the tag and notes guard separately from Cargo's metadata producer.
            check = 'cargo() { echo "$METADATA"; }\n' + check_version
            env['METADATA'] = json.dumps({'packages': [{'version': '0.0.1'}]})
            step(check, False)
            env['METADATA'] = json.dumps({'packages': [{'version': version}]})
            step(check, notes is not None)
            if notes is None:
                return
        step(package, channel != 'invalid')
        if channel == 'invalid':
            return
        if corrupt:
            (root / 'dist' / deb).write_bytes(b'broken')
        step("gh() { printf '%s\\n' \"$@\" > ../argv; }\n" + publish, not corrupt)
        if corrupt:
            assert not (root / 'argv').exists()
            return
        argv = (root / 'argv').read_text().splitlines()
        assert argv[:5] == ['release', 'create', tag, deb.replace('~', '.'), 'SHA256SUMS']
        assert '--verify-tag' in argv
        assert ('--draft' in argv) == ('draft' in channel)
        assert ('--latest' in argv) == (channel == 'stable')
        assert ('--prerelease' in argv) == ('-rc.' in tag)
        if channel != 'stable':
            return
        assert (root / 'out').read_text().strip() == 'stable=true'
        assert argv[-2:] == ['--notes-file', tag + '.md']
        for fault in ('none', 'prerelease', 'corrupt'):
            env['STATE'] = json.dumps(dict(tagName=tag, isDraft=False, isPrerelease=fault == 'prerelease'))
            env['FAULT'] = fault
            step('''gh() {
                if [[ $2 == view ]]; then echo "$STATE"
                elif [[ $2 == download ]]; then
                    mkdir -p verified
                    cp dist/*.deb dist/SHA256SUMS verified/
                    if [[ $FAULT == corrupt ]]; then echo broken >> verified/*.deb; fi
                else return 1; fi
            }
            ''' + verify, fault == 'none')

exercise('v8.12.3', 'valid', 'stable')
exercise('v8.12.3', 'valid', 'stable', manual=True)
exercise('v8.12.3', None, 'invalid', manual=True)
exercise('v8.12.3', 'valid', 'stable', corrupt=True)
exercise('v8.12.3', '', 'invalid')
exercise('v8.12.3', 'wrong version', 'invalid')
exercise('v8.12.3', None, 'draft')
exercise('v8.12.3-rc.5', 'valid', 'preview')
exercise('v8.12.3-rc.5', None, 'preview-draft')
print('Offline release channels, package checks and artifact validation passed')
