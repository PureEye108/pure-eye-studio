#!/usr/bin/env python3
"""Makes what the automatic update needs from an unpacked program.
update.py FOLDER KIND TAG OUT [PREVIOUS.json] [--pack NAME=PATTERN ...]
FOLDER: the folder of the program (on a Mac: the folder Contents of the app). KIND: Studio-windows-x64 and so on.
Writes OUT/update-KIND.json (the list the program reads) and one zip for each pack that is new. A pack whose files did not change keeps its old address, so the users do not fetch it again.
Large files that seldom change (models, films) are in no pack; when a version changes one of them, name it: --pack models-190='models/remove.onnx'."""
import fnmatch, hashlib, json, os, sys, zipfile
a = sys.argv[1:]; more = []
while '--pack' in a: i = a.index('--pack'); more.append(a[i + 1].split('=', 1)); del a[i:i + 2]
folder, kind, tag, out = a[:4]; old = {}
if len(a) > 4 and os.path.isfile(a[4]):
    try: old = json.load(open(a[4], encoding='utf8'))
    except ValueError: pass
base = os.environ.get('UPDATE_BASE', 'https://github.com/PureEye108/pure-eye-studio/releases/download/') + tag + '/'
name = 'pure-eye-' + kind.split('-')[0].lower(); win = '-windows-' in kind; mac = '-mac-' in kind
exe = 'MacOS/' + name if mac else ('Pure Eye ' + kind.split('-')[0] + '.exe' if win else name); r = 'Resources/' if mac else ''
packs = [['program', [exe, r + '*.txt', r + '*.md', r + '*.html', r + 'languages/*.txt', r + 'licences/*'] + (['Info.plist'] if mac else [])], ['editor', [r + 'pure_eye_details.dll', r + 'libpure_eye_details.*']]] + [[n, [r + p]] for n, p in more]
files = sorted(os.path.relpath(os.path.join(d, f), folder).replace(os.sep, '/') for d, _, l in os.walk(folder) for f in l)
def digest(p):
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''): h.update(b)
    return h.hexdigest()
res = dict(version=tag.lstrip('v'), files=[], packs={}, news=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'news.json'), encoding='utf8'))); os.makedirs(out, exist_ok=True); used = set()
assert exe in files, exe + ' is not in the folder'
for n, pats in packs:
    l = [f for f in files if f not in used and any(fnmatch.fnmatchcase(f, p) and f.count('/') == p.count('/') for p in pats)]; used |= set(l)
    if not l: continue
    e = [dict(path=f, sum=digest(os.path.join(folder, f)), pack=n, **(dict(run=True) if f == exe else {})) for f in l]; was = [x for x in old.get('files', []) if x['pack'] == n]
    if was and {x['path']: x['sum'] for x in was} == {x['path']: x['sum'] for x in e}: res['packs'][n] = old['packs'][n]; print(n, 'did not change')
    else:
        z = f'Update-{kind}-{tag.lstrip("v")}-{n}.zip'; p = os.path.join(out, z)
        with zipfile.ZipFile(p, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as o:
            for f in l: o.write(os.path.join(folder, f), f)
        res['packs'][n] = dict(url=base + z, size=os.path.getsize(p), sum=digest(p)); print(n, len(l), 'files', os.path.getsize(p))
    res['files'] += e
# packs of earlier versions that are not made now stay in the list
for n, p in old.get('packs', {}).items():
    if n not in res['packs']: k = [x for x in old['files'] if x['pack'] == n and x['path'] not in used]; res['files'] += k; res['packs'].update({n: p} if k else {})
json.dump(res, open(os.path.join(out, f'update-{kind}.json'), 'w', encoding='utf8'), ensure_ascii=False, indent=0); print('list', len(res['files']), 'files')
