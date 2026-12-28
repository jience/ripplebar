"""Offline fixtures for the CLI adapters, no accounts or chat history required."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile
import time
from unittest.mock import patch

tool = Path(__file__).resolve().parents[1] / 'scripts/island-usage'
now = int(time.time())
with tempfile.TemporaryDirectory() as path:
    root = Path(path) / 'island'
    home = Path(path) / 'home with spaces'
    home.mkdir()
    os.environ.update(HOME=str(home), XDG_CONFIG_HOME=path, XDG_STATE_HOME=path,
                      CLAUDE_CONFIG_DIR=str(home / '.claude'), NVM_DIR=str(home / '.nvm'))

    def run(*args, payload=None, ok=True):
        child = subprocess.run([tool, *args], capture_output=True, text=True,
                               input=json.dumps(payload), timeout=5,
                               env=dict(os.environ, XDG_STATE_HOME=path))
        assert (child.returncode == 0) == ok, child.stderr
        assert 'private-example' not in child.stderr + child.stdout
        return child.stdout

    def fields(name, suffix='.usage'):
        file = root / (name + suffix)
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

    # GNOME has a different PATH than the user's interactive nvm session.
    npm = home / '.nvm/versions/node/v24.21.0/bin'
    npm.mkdir(parents=True)
    peer.rename(npm / 'codex')
    os.environ['PATH'] = str(home)
    run('codex', '--auto')
    assert fields('ChatGPT', '.auto')[1:3] == ['session', '33']
    dual = {'rateLimits': {
        'primary': {'windowDurationMins': 300, 'usedPercent': 23, 'resetsAt': now + 1000},
        'secondary': {'windowDurationMins': 10080, 'usedPercent': 77, 'resetsAt': now + 172000}}}
    run('codex','--auto','--stdin',payload=dual)
    assert fields('ChatGPT','.auto')[:3] == ['v2', 'session', '23']
    assert fields('ChatGPT','.auto')[6:8] == ['77', str(now + 172000)]
    dual['rateLimits']['secondary']['usedPercent'] = 110
    run('codex','--auto','--stdin',payload=dual)
    assert fields('ChatGPT','.auto')[:3] == ['v1','session','23']
    assert fields('ChatGPT','.auto')[-1].endswith('=33')
    run('codex', '--auto', '--stdin', payload={'rateLimitsByLimitId': {'codex': {
        'secondary': {'usedPercent': 60, 'windowDurationMins': 10080, 'resetsAt': now + 1000}}}})
    assert fields('ChatGPT', '.auto')[1:3] == ['weekly', '60']
    assert fields('ChatGPT')[1:3] == ['session', '33']

    config = root / 'config.ini'
    config.write_text('[Island]\nClaudeAuto=true\nGeminiAuto=true\nGeminiTarget=37\n')
    claude = home / '.claude/settings.json'
    claude.parent.mkdir()
    original = {'statusLine': {'type': 'command', 'padding': 3,
                'command': '/usr/bin/python3 -c \'import sys,json; print(json.load(sys.stdin)["model"])\''},
                'unrelated': {'preserved': True}}
    claude.write_text(json.dumps(original))
    run('connect', 'claude')
    run('connect', 'claude')
    cmd = json.loads(claude.read_text())['statusLine']['command']
    assert cmd.count('hook claude') == 1

    def invoke(command, payload, expected):
        call = subprocess.run(['/bin/sh', '-c', command], input=json.dumps(payload),
                              text=True, capture_output=True, check=True, timeout=5)
        assert call.stdout.strip() == expected and not call.stderr

    invoke(cmd, {'model':'existing-line','rate_limits':{
        'five_hour': {'resets_at':now+600,'used_percentage':21},
        'seven_day': {'resets_at':now+86400,'used_percentage':64}}}, 'existing-line')
    assert fields('Claude','.auto')[:3] == ['v2','session','21']
    assert fields('Claude','.auto')[6:8] == ['64', str(now+86400)]

    invoke(cmd, {'rate_limits': {'five_hour': {'resets_at': now + 600, 'used_percentage': 27}},
                 'model': 'existing-line', 'unused': 'private-example'}, 'existing-line')
    assert fields('Claude', '.auto')[1:3] == ['session', '27']
    invoke(cmd, {'model': 'existing-line', 'context_window': {'used_percentage': 21}}, 'existing-line')
    assert fields('Claude', '.auto')[1:3] == ['session', '27']
    (root / 'Claude.auto').unlink()
    invoke(cmd, {'model': 'existing-line', 'context_window': {'used_percentage': 21}}, 'existing-line')
    assert fields('Claude', '.auto')[1:3] == ['context', '21']
    assert fields('Claude')[2] == '41'
    run('disconnect', 'claude')
    assert json.loads(claude.read_text()) == original
    claude.write_text('{"other":1,"other":2}')
    run('connect', 'claude', ok=False)
    assert claude.read_text() == '{"other":1,"other":2}'
    claude.unlink()
    run('connect', 'claude')
    invoke(json.loads(claude.read_text())['statusLine']['command'], {'rate_limits': {
        'seven_day': {'resets_at': now + 1200, 'used_percentage': 8}}}, '')
    assert fields('Claude', '.auto')[1:3] == ['weekly', '8']
    run('disconnect', 'claude')
    assert json.loads(claude.read_text()) == {}

    gemini = home / '.gemini/settings.json'
    gemini.parent.mkdir()
    existing = {'hooks': {'AfterAgent': [{'hooks': [{'type': 'command', 'command': 'echo {}'}]}]}}
    gemini.write_text(json.dumps(existing))
    run('connect', 'gemini')
    run('connect', 'gemini')
    hooks = json.loads(gemini.read_text())['hooks']['AfterAgent']
    assert len(hooks) == 2
    cmd = hooks[-1]['hooks'][0]['command']
    for _ in range(2):
        invoke(cmd, {'prompt': 'private-example'}, '{}')
    assert fields('Gemini', '.auto')[1:4] == ['turns', '2', '37']
    for reason in ['GeminiManual=true', 'GeminiEnabled=false', 'aiRank=0', 'GeminiAuto=false']:
        config.write_text('[Island]\nGeminiAuto=true\n' + reason + '\n')
        invoke(cmd, {}, '{}')
        assert fields('Gemini', '.auto')[2] == '2'
    run('disconnect', 'gemini')
    assert json.loads(gemini.read_text()) == existing

    original = fields('DeepSeek')
    for amount in ['19.54', '12.21', '12.21']:
        run('deepseek', '--auto', '--stdin', payload={'balance_infos': [
            {'currency': 'CNY', 'total_balance': amount}], 'other': 'private-example'})
        balance = fields('DeepSeek', '.auto')
        assert balance[1:3] == ['balance_cny', amount] and balance[-1].endswith('=' + amount)
    for invalid in ([], [{'currency': 'EUR', 'total_balance': 1}], [{'currency': 'USD', 'total_balance': 'NaN'}]):
        run('deepseek', '--auto', '--stdin', payload={'balance_infos': invalid}, ok=False)
        assert fields('DeepSeek', '.auto') == balance
        assert (root / 'DeepSeek.failed').read_bytes() == b''
    run('deepseek', '--auto', '--stdin', payload={'balance_infos': [{'currency': 'USD', 'total_balance': 0}]})
    assert not (root / 'DeepSeek.failed').exists()
    assert fields('DeepSeek', '.auto')[1:3] == ['balance_usd', '0']
    assert fields('DeepSeek') == original

    adapter = runpy.run_path(str(tool))
    with patch('http.client.HTTPSConnection') as https, patch.dict(os.environ, DEEPSEEK_API_KEY='private-example'):
        connection = https.return_value
        response = connection.getresponse.return_value
        response.status = 200
        response.read.return_value = b'{"balance_infos":[]}'
        assert adapter['deepseek_balance']() == {'balance_infos': []}
        https.assert_called_once_with('api.deepseek.com', timeout=10)
        connection.request.assert_called_once_with('GET', '/user/balance',
                                                   headers={'Authorization': 'Bearer private-example'})
        response.status = 302
        try:
            adapter['deepseek_balance']()
        except ValueError:
            pass
        else:
            raise AssertionError('redirect must fail closed')
        assert connection.request.call_count == 2
    print('Automatic sources, CLI hook round trips, privacy, nvm and HTTPS balance checks passed')
