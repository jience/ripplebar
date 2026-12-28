"""Offline fixtures for the CLI adapters, no accounts or chat history required."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

tool = Path(__file__).resolve().parents[1] / 'scripts/island-usage'
now = int(time.time())
with tempfile.TemporaryDirectory() as path:
    root = Path(path) / 'island'

    def run(*args, payload=None, ok=True):
        child = subprocess.run([tool, *args], capture_output=True, text=True,
                               input=json.dumps(payload), timeout=5,
                               env=dict(os.environ, XDG_STATE_HOME=path))
        assert (child.returncode == 0) == ok, child.stderr
        assert 'private-example' not in child.stderr + child.stdout
        return child.stdout

    def fields(name):
        file = root / (name + '.usage')
        assert file.stat().st_mode & 0o777 == 0o600
        record = file.read_text()
        assert 'private-example' not in record
        return record.split()

    for value in (63, 68, 41):
        run('claude', payload={'rate_limits': {'five_hour': {
            'resets_at': now + 900, 'used_percentage': value}}, 'prompt': 'private-example'})
    assert fields('Claude')[:4] == ['v1', 'session', '41', '100']
    assert fields('Claude')[-1].endswith('=68')
    run('codex', '--stdin', '--weekly', payload={'rateLimits': {'secondary': {
        'usedPercent': 42, 'windowDurationMins': 10080, 'resetsAt': now + 600}}})
    assert fields('ChatGPT')[1:3] == ['weekly', '42']
    # A disposable stdio peer checks the request sequence without starting Codex.
    peer = Path(path) / 'codex'
    peer.write_text("""#!/usr/bin/python3
import sys, json, time
assert sys.argv[1:] == ['app-server']
for method in ['initialize', 'initialized', 'account/rateLimits/read']:
    req = json.loads(input())
    assert req['method'] == method
    if 'id' in req:
        result = {'rateLimits': {'primary': {'usedPercent': 33,
                  'resetsAt': int(time.time()) + 1000, 'windowDurationMins': 300}}}
        print(json.dumps({'id': req['id'], 'result': result}), flush=True)
""")
    peer.chmod(0o700)
    os.environ['PATH'] = path
    run('codex')
    assert fields('ChatGPT')[1:3] == ['session', '33']
    assert run('gemini', '--limit', '50').strip() == '{}'
    run('gemini', '--limit', '50')
    assert fields('Gemini')[1:4] == ['requests', '2', '50']
    for cost in ('0.10', '0.20'):
        run('add', 'deepseek', cost, '--unit', 'cny', '--limit', '30')
    before = fields('DeepSeek')
    assert before[1:4] == ['cny', '0.3', '30']
    for invalid in ('-1', 'NaN', 'Infinity', '1e400'):
        run('add', 'deepseek', invalid, '--unit', 'cny', '--limit', '30', ok=False)
    assert fields('DeepSeek') == before
    run('tokens', 'deepseek', '--limit', '100000', payload={
        'usage': {'total_tokens': 126}, 'content': 'private-example'})
    assert fields('DeepSeek')[1:4] == ['tokens', '126', '100000']
    run('tokens', 'gemini', '--limit', '100', payload={'usageMetadata': {'totalTokenCount': 32}})
    assert fields('Gemini')[1:4] == ['tokens', '32', '100']
    run('claude', payload={'rate_limits': {'five_hour': {
        'resets_at': now - 1, 'used_percentage': 3}}}, ok=False)
    assert fields('Claude')[2] == '41'
    print('Usage adapters, expiry, privacy and accounting passed')
