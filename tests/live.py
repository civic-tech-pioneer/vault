"""The J1 journey through a real watane preview (TECHNICAL 5), on the vault (the repository root)
and on the scripted fake (`fake/`): a consumer with the scope `jev.key` and one with no scope,
an environment fixture, the page's list and log, and an agent refused `manage`.

Run from anywhere: `python3 tests/live.py`. Needs `watane-dev` and `watane` (0.1.5-rc.3 or later)
on PATH. Each provider gets its own preview, stopped at the end.
"""
import json
import re
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FIXTURES = os.path.join(ROOT, 'tests', 'fixtures')

TYPED = 'typed-jev-secret-1f9a'
REPLACED = 'typed-jev-secret-2c7d'
ENV = {'WATANE_VAULT_GH_TOKEN': 'env-gh-secret-83b1', 'WATANE_VAULT_JEV_KEY': 'env-jev-secret-5e02'}
# Set in the host environment of watane-dev, never in the fixture: a preview must not see it.
HOST_ONLY = {'WATANE_VAULT_HOST_ONLY': 'host-only-secret-77c4'}
SECRETS = [TYPED, REPLACED] + list(ENV.values()) + list(HOST_ONLY.values())


def dev(*args):
    out = subprocess.run(['watane-dev', *args, '--json'], text=True, capture_output=True,
                         env={**os.environ, **HOST_ONLY})
    result = json.loads(out.stdout.splitlines()[-1])
    assert result['ok'], (args, result['errors'])
    return result['result']


def post(url, body, headers=None):
    req = urllib.request.Request(url, json.dumps(body).encode(), headers={
        'Content-Type': 'application/json', **(headers or {})})
    return json.load(urllib.request.urlopen(req))


def tool(preview, name, args=None):
    """An agent's call through the preview's MCP toolset; the tool's value, or ('error', text)."""
    reply = post(preview['mcp']['url'], {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call',
                                         'params': {'name': name, 'arguments': args or {}}},
                 {'Authorization': 'Bearer ' + preview['mcp']['token']})
    assert 'error' not in reply, reply
    text = reply['result']['content'][0]['text']
    if reply['result'].get('isError'):
        return ('error', text)
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        return text


def page(preview, local, fn, args=None):
    """A call from the page of the mod `local`, as its own origin sends it."""
    origin = [p['url'] for p in preview['pages'] if '//' + local + '.' in (p['url'] or '')][0].rstrip('/')
    port = preview['mcp']['url'].split(':')[2].split('/')[0]
    reply = post('http://localhost:' + port + '/call', {'fn': fn, 'args': args},
                 {'Host': local + '.localhost:' + port, 'Origin': origin})
    assert 'error' not in reply, reply
    return reply['value']


def consumer(name, provider):
    """A copy of a consumer fixture whose provider `vault` is the folder `provider`."""
    folder = os.path.join(tempfile.mkdtemp(), name)
    shutil.copytree(os.path.join(FIXTURES, name), folder,
                    ignore=shutil.ignore_patterns('target', 'logic.wasm'))
    with open(os.path.join(folder, '.watane-dev.json'), 'w') as f:
        json.dump({'local_providers': {'vault': provider}}, f)
    return folder


def no_secret(what, value):
    """F-SECRET-1, F-SECRET-2: no value in a list, a log or an error."""
    text = json.dumps(value)
    for secret in SECRETS:
        assert secret not in text, (what, value)


def page_files(preview):
    """F-PAGE-4, F-SECRET-1: the page has add, replace and delete, a password field it clears,
    and calls only `manage`, none of which returns a value. Its look is for a person."""
    origin = [p['url'] for p in preview['pages'] if '//vault.' in (p['url'] or '')][0]
    port = preview['mcp']['url'].split(':')[2].split('/')[0]
    fetch = lambda path: urllib.request.urlopen(urllib.request.Request(
        'http://localhost:' + port + '/' + path, headers={'Host': 'vault.localhost:' + port})).read().decode()
    html, js = fetch('index.html'), fetch('app.js')
    assert 'id="value" name="value" type="password"' in html, origin
    # The submit handler clears the value field before it calls manage.set.
    submit = js[js.index("form.addEventListener('submit'"):]
    assert submit.index("valueInput.value = '';") < submit.index("manage('set'"), submit
    # F-PAGE-1 to 3, F-PAGE-5: what the page draws: the hidden-environment note, the reference's
    # variable name, the callers, and the log's columns, with a bad key shown without its text.
    assert "'hides the environment value'" in js and 'info.typed && info.environment' in js
    assert "'reads ' + info.reference" in js
    assert "info.callers.join(', ')" in js
    assert '<th>Key</th><th>Source</th><th>Read by</th>' in html
    assert '<th>When</th><th>Mod</th><th>Key</th><th>Outcome</th>' in html
    for drawn in ["entry['at-ms']", 'entry.caller', "entry.key === null ? '(bad key)'", 'OUTCOME[entry.outcome]']:
        assert drawn in js, drawn
    called = sorted(set(re.findall(r"manage\('([a-z]+)'", js)))
    assert called == ['delete', 'list', 'log', 'set'], called
    assert 'watane.call(' in js and js.count('watane.call(') == 1
    assert "'Replace'" in js and "'Delete'" in js and 'Save</button>' in html


def journey(provider, real):
    scoped = consumer('consumer-scoped', provider)
    unscoped = consumer('consumer-none', provider)
    fixture = os.path.join(tempfile.mkdtemp(), 'env.json')
    with open(fixture, 'w') as f:
        json.dump(ENV, f)
    preview = dev('serve', '--dir', scoped, '--env-fixture', fixture)
    try:
        dev('test', '--dir', unscoped)
        installed = post(preview['api'] + 'install', {'folders': [provider, scoped, unscoped]})
        assert 'error' not in installed, installed
        get = lambda who, key: tool(preview, who + '_probe_get', {'key': key})
        keys = lambda who: tool(preview, who + '_probe_keys')

        if real:
            # F-KEY-2: Alice types jev.key on the page; the environment gives gh.token (F-KEY-4).
            assert page(preview, 'vault', 'manage.set', {'key': 'jev.key', 'value': TYPED}) == {'ok': None}
        else:
            # F-FAKE-1: a maker's agent scripts the fake.
            for key, value in [('jev.key', TYPED), ('gh.token', ENV['WATANE_VAULT_GH_TOKEN'])]:
                put = tool(preview, 'vault_script_put', {'key': key, 'value': value})
                assert put == 'set ' + key, put

        # F-READ-1, F-KEY-5: the scoped consumer reads the typed value, which wins over the environment.
        assert get('consumer-scoped', 'jev.key') == 'ok:' + TYPED
        # F-READ-5: its keys are jev.key alone.
        assert keys('consumer-scoped') == ['jev.key']
        # F-READ-2: gh.token exists but is outside its scope.
        assert get('consumer-scoped', 'gh.token') == 'err:not-in-scope'
        # F-READ-4: a bad key, before the scope.
        assert get('consumer-scoped', 'Not A Key') == 'err:bad-key'
        # F-READ-6: no scope, no key.
        assert get('consumer-none', 'jev.key') == 'err:not-in-scope'
        assert keys('consumer-none') == []

        if real:
            page_files(preview)
        if not real:
            # F-FAKE-1: the agent forgets a fixture value; the scoped consumer still reads its own.
            assert tool(preview, 'vault_script_remove', {'key': 'gh.token'}) == 'removed gh.token'
            assert get('consumer-scoped', 'jev.key') == 'ok:' + TYPED
            # The fake keeps no log and has no manage (TECHNICAL 4).
            return

        # F-SECRET-3: an agent is refused the managing functions.
        assert tool(preview, 'vault_manage_list') == ('error', 'not-page')
        assert tool(preview, 'vault_manage_set', {'key': 'x.y', 'value': 'v'}) == ('error', 'not-page')
        assert tool(preview, 'vault_manage_delete', {'key': 'jev.key'}) == ('error', 'not-page')
        assert tool(preview, 'vault_manage_log') == ('error', 'not-page')
        # The refused delete left the typed value.
        assert {r['key']: r for r in page(preview, 'vault', 'manage.list')['ok']}['jev.key']['typed']
        # F-READ-6: an agent reads nothing either.
        assert tool(preview, 'vault_read_get', {'key': 'jev.key'}) == ('error', 'not-in-scope')

        listed = page(preview, 'vault', 'manage.list')
        no_secret('list', listed)
        rows = {row['key']: row for row in listed['ok']}
        # F-FAKE-3: the preview's vault sees the fixture variables and nothing of the host's
        # (HOST_ONLY would list as host.only).
        assert sorted(rows) == ['gh.token', 'jev.key'], sorted(rows)
        # F-PAGE-1, F-PAGE-2, F-PAGE-3: sources, the hidden environment value, callers per key.
        assert rows['jev.key']['source'] == 'typed' and rows['jev.key']['environment'], rows
        assert rows['jev.key']['callers'] == ['local/consumer-scoped'], rows
        assert rows['gh.token']['source'] == 'environment' and rows['gh.token']['callers'] == [], rows

        log = page(preview, 'vault', 'manage.log')
        no_secret('log', log)
        seen = [(e['caller'], e['key'], e['outcome']) for e in log['ok']]
        # F-LOG-1, F-PAGE-5: newest first; the read, the refusals, a bad key without its text.
        # F-LOG-4: the four listings of keys above added no entry.
        assert seen == [
            ('local/consumer-none', 'jev.key', 'not-in-scope'),
            ('local/consumer-scoped', None, 'bad-key'),
            ('local/consumer-scoped', 'gh.token', 'not-in-scope'),
            ('local/consumer-scoped', 'jev.key', 'read'),
        ], seen

        # F-KEY-2: replace; F-KEY-3: delete, and the environment value applies again.
        assert page(preview, 'vault', 'manage.set', {'key': 'jev.key', 'value': REPLACED}) == {'ok': None}
        assert get('consumer-scoped', 'jev.key') == 'ok:' + REPLACED
        assert page(preview, 'vault', 'manage.delete', {'key': 'jev.key'}) == {'ok': None}
        assert get('consumer-scoped', 'jev.key') == 'ok:' + ENV['WATANE_VAULT_JEV_KEY']
        # F-KEY-6: a reference reads its variable at each use.
        assert page(preview, 'vault', 'manage.set',
                    {'key': 'jev.key', 'value': '${WATANE_VAULT_GH_TOKEN}'}) == {'ok': None}
        assert get('consumer-scoped', 'jev.key') == 'ok:' + ENV['WATANE_VAULT_GH_TOKEN']
        no_secret('list', page(preview, 'vault', 'manage.list'))
    finally:
        subprocess.run(['watane-dev', 'serve', '--stop', '--dir', scoped], check=True,
                       stdout=subprocess.DEVNULL)


def main():
    journey(ROOT, real=True)
    print('live (vault): typed and environment keys, scoped read, refusals, page list and log, '
          'replace, delete, reference: passed')
    # F-FAKE-2: the same consumers and assertions of the read interface, on the fake.
    journey(os.path.join(ROOT, 'fake'), real=False)
    print('live (fake): scripted keys, scoped read and refusals: passed')


if __name__ == '__main__':
    sys.exit(main())
