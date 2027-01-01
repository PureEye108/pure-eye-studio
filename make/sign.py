#!/usr/bin/env python3
"""Signs the lists of the automatic update, on the maker's own computer. Needs only Python; for `release` also the GitHub tool gh.
sign.py key                     makes the main and the spare key in the secret folder and shows the two public keys
sign.py release TAG [FOLDER]    gets all update-*.json of a release, shows what is in them, signs them, adds the .sig files to the release.
                                FOLDER: the folder "Pure Eye Studio" of this computer; the Windows files in the list must be the same as there
sign.py file KIND LIST.json     signs one list (KIND: Studio-windows-x64 and so on), writes LIST.json.sig
The secret folder is "Pure Eye update key" in the home folder (or PURE_EYE_KEYS). Never copy it to GitHub or into the folder of the program."""
import hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
REPO = 'PureEye108/pure-eye-studio'
# ---------- Ed25519, after RFC 8032 ----------
P = 2**255 - 19; L = 2**252 + 27742317777372353535851937790883648493; D = -121665 * pow(121666, P - 2, P) % P; I = pow(2, (P - 1) // 4, P)
def add(a, b):
    A = (a[1] - a[0]) * (b[1] - b[0]) % P; B = (a[1] + a[0]) * (b[1] + b[0]) % P; C = 2 * a[3] * b[3] * D % P; E_ = 2 * a[2] * b[2] % P
    e, f, g, h = B - A, E_ - C, E_ + C, B + A; return (e * f % P, g * h % P, f * g % P, e * h % P)
def mul(s, p):
    q = (0, 1, 1, 0)
    while s > 0:
        if s & 1: q = add(q, p)
        p = add(p, p); s >>= 1
    return q
def base():
    y = 4 * pow(5, P - 2, P) % P; x2 = (y * y - 1) * pow(D * y * y + 1, P - 2, P); x = pow(x2, (P + 3) // 8, P)
    if (x * x - x2) % P: x = x * I % P
    if x & 1: x = P - x
    return (x, y, 1, x * y % P)
G = base()
def pack(p): z = pow(p[2], P - 2, P); x, y = p[0] * z % P, p[1] * z % P; return (y | (x & 1) << 255).to_bytes(32, 'little')
def secret(k): h = hashlib.sha512(k).digest(); a = int.from_bytes(h[:32], 'little'); return a & (1 << 254) - 8 | 1 << 254, h[32:]
def public(k): return pack(mul(secret(k)[0], G))
def num(b): return int.from_bytes(hashlib.sha512(b).digest(), 'little') % L
def sign(k, m): a, pre = secret(k); A = pack(mul(a, G)); r = num(pre + m); R = pack(mul(r, G)); return R + ((r + num(R + A + m) * a) % L).to_bytes(32, 'little')
# ---------- the work ----------
def home(): return Path(os.environ.get('PURE_EYE_KEYS') or Path.home() / 'Pure Eye update key')
def main_key():
    f = home() / 'main.key'
    if not f.is_file(): sys.exit(f'There is no key in {home()}. Copy it back from the USB stick.')
    return bytes.fromhex(f.read_text().strip())
def sign_list(kind, data): return sign(main_key(), f'pure-eye-update {kind}\n'.encode() + data).hex()
def key():
    d = home(); d.mkdir(parents=True, exist_ok=True)
    for n in ('main', 'spare'):
        f = d / f'{n}.key'
        if f.exists(): print(n, 'key is there already, it stays'); continue
        with os.fdopen(os.open(f, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), 'w') as o: o.write(os.urandom(32).hex() + '\n')
    t = '# The public keys of the maker for the automatic update, one in each line. Made by make/sign.py. The secret keys do NOT belong here.\n' + ''.join(public(bytes.fromhex((d / f'{n}.key').read_text().strip())).hex() + '\n' for n in ('main', 'spare'))
    (d / 'update-keys.txt').write_text(t, newline='\n'); print(t + f'\nThese two lines are public; they are also in {d / "update-keys.txt"}.\nSECRET: main.key and spare.key. Copy the folder to a USB stick now. Never send it to anybody.')
def release(tag, folder=None):
    gh = shutil.which('gh') or next((str(p) for p in Path(os.environ.get('LOCALAPPDATA', '.')).glob('*Publish/**/gh.exe')), None)
    if not gh: sys.exit('The GitHub tool gh is missing.')
    main_key(); t = Path(tempfile.mkdtemp()); subprocess.run([gh, 'release', 'download', tag, '-R', REPO, '-p', 'update-*.json', '-D', str(t)], check=True); l = sorted(t.glob('update-*.json')); out = []
    if not l: sys.exit('This release has no lists yet.')
    for f in l:
        kind = f.stem[len('update-'):]; data = f.read_bytes(); v = json.loads(data)
        if v['version'] != tag.lstrip('v'): sys.exit(f'{f.name} is for version {v["version"]}, not {tag}. Nothing was signed.')
        note = 'not compared (built on GitHub)'
        if folder and kind.endswith('windows-x64'):
            d = Path(folder) if kind.startswith('Studio') else Path(folder).parent / 'Pure Eye Viewer'; bad = [x['path'] for x in v['files'] if x['path'].endswith(('.exe', '.dll')) and (not (d / x['path']).is_file() or hashlib.sha256((d / x['path']).read_bytes()).hexdigest() != x['sum'])]
            if bad: sys.exit(f'{f.name}: not the same as in {d}: {", ".join(bad)}. Nothing was signed.')
            note = f'programs are the same as in {d}'
        print(f'{kind}: version {v["version"]}, {len(v["files"])} files, {note}'); s = f.with_name(f.name + '.sig'); s.write_text(sign_list(kind, data) + '\n', newline='\n'); out.append(str(s))
    subprocess.run([gh, 'release', 'upload', tag, *out, '-R', REPO, '--clobber'], check=True); print(len(out), 'signatures added to', tag)
if __name__ == '__main__':
    a = sys.argv[1:]
    if a == ['key']: key()
    elif a[:1] == ['release'] and len(a) in (2, 3): release(*a[1:])
    elif a[:1] == ['file'] and len(a) == 3: Path(a[2] + '.sig').write_text(sign_list(a[1], Path(a[2]).read_bytes()) + '\n', newline='\n'); print('signed')
    else: sys.exit(__doc__)
