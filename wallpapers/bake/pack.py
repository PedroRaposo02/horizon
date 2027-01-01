# From the painted pictures in raw/ to src/data/<name>.js, which the player reads. python pack.py blackhole
import sys, os, io, json, base64
import numpy as np
from PIL import Image
from scipy.ndimage import map_coordinates, zoom, gaussian_filter
HERE = os.path.dirname(os.path.abspath(__file__)); RAW = os.path.join(HERE, 'raw')
def jpg(im, q=90):
    b = io.BytesIO(); im.save(b, 'JPEG', quality=q, subsampling=0, optimize=True, progressive=False)
    return 'data:image/jpeg;base64,' + base64.b64encode(b.getvalue()).decode()
def half(a): h, w = a.shape[:2]; return {'w': w, 'h': h, 'half': base64.b64encode(a.astype(np.float16).tobytes()).decode()}
def pic(n): return Image.open(os.path.join(RAW, n + '.png')).convert('RGB')
def smooth_along(im, flow, reach=3.0):
    """Takes the grain out along the stream only, so that threads stay as sharp as they are."""
    a = np.asarray(im, np.float32); H, W = a.shape[:2]; f = flow[::-1]
    vx = zoom(f[..., 0], (H / f.shape[0], W / f.shape[1]), order=1); vy = -zoom(f[..., 1], (H / f.shape[0], W / f.shape[1]), order=1)
    l = np.hypot(vx, vy); k = np.clip(l / .01, 0, 1) / np.maximum(l, 1e-6); vx *= k; vy *= k; y, x = np.mgrid[0:H, 0:W].astype(np.float32); out = a * 1.0; n = 1.0
    for d in range(1, 5):
        g = float(np.exp(-(d / reach) ** 2 * .8))
        for s in (-1, 1): out += g * np.dstack([map_coordinates(a[..., c], [y + s * d * vy, x + s * d * vx], order=1, mode='nearest') for c in range(3)]); n += g
    return Image.fromarray(np.clip(out / n + .5, 0, 255).astype(np.uint8))
def stream(end, n='blackhole'):
    f = np.load(os.path.join(RAW, f'{n}_flow{end}.npy')).copy()
    # Where there is hardly any gas nothing is carried along, nor right at the rim of the shadow, which must stay put.
    e = gaussian_filter(f[..., 2], 1.8); w = np.clip((e - .45) / .45, 0, 1); w = w * w * (3 - 2 * w)
    for c in range(2): f[..., c] = gaussian_filter(f[..., c], .8) * w
    l = np.hypot(f[..., 0], f[..., 1]); cap = .15 * np.tanh(l / .15) / np.maximum(l, 1e-6) # nothing travels so far that it leaves its ring
    for c in range(2): f[..., c] *= cap
    # How fast the stream turns, so that the player can follow it around the hole on an arc and not on a straight line.
    vx, vy = gaussian_filter(f[..., 0], 1.6), gaussian_filter(f[..., 1], 1.6); step = 2 * (1.0240 if end else 16 / 9) / f.shape[1]
    ax, ay = (vx * np.gradient(c, step, axis=1) + vy * np.gradient(c, step, axis=0) for c in (vx, vy)); q = vx * vx + vy * vy
    f[..., 3] = gaussian_filter(np.clip((vx * ay - vy * ax) / (q + 4e-4), -1.1, 1.1), 2.0)
    d = {'flow': half(f), 'sky': jpg(pic(n + '_sky0' + end))}
    for k in range(8): g = smooth_along(pic(f'{n}_gas{k}{end}'), f); d[f'gas{k}'] = jpg(g.resize((820, 473), Image.LANCZOS) if end else g, 88) # on the laptop there is only a faint edge of it
    return d
def blackhole(): return stream('')
def clouds(end, n='nebula', name='clouds', blur=18):
    f = np.load(os.path.join(RAW, f'{n}_flow{end}.npy')).copy(); hid = f[..., 1]; z = np.where(hid > .02, f[..., 0], 12.0)
    f[..., 0] = gaussian_filter(z, blur); f[..., 1] = gaussian_filter(hid, 1.5)
    # Slow eddies: the stream around random hills has no sources, so the clouds turn and never pile up.
    r = np.random.default_rng(4); hill = gaussian_filter(r.standard_normal(hid.shape), 34); hill /= hill.std(); gy, gx = np.gradient(hill); m = np.hypot(gx, gy).std() * 2
    f[..., 2] = gy / m; f[..., 3] = -gx / m
    return {'far': half(f), name: jpg(pic(n + '_gas0' + end), 92), 'sky': jpg(pic(n + '_sky0' + end))}
def nebula(): return clouds('')
def galaxy(): return {**{f'gal{k}': jpg(pic(f'galaxy_gas{k}'), 88) for k in range(8)}, 'sky': jpg(pic('galaxy_sky0'))}
# The scenes that go on over the laptop: the same function gives both parts.
def pillars(end=''): return clouds(end, 'pillars', 'gas', 9)
def redstar(end=''): return {**{f'surf{k}': jpg(pic(f'redstar_gas{k}{end}'), 89) for k in range(6)}, 'sky': jpg(pic('redstar_sky0' + end))}
def remnant(end=''): return {'gas': jpg(pic('remnant_gas0' + end), 92), 'sky': jpg(pic('remnant_sky0' + end))}
def pulsar(end=''): return {'cage': jpg(pic('pulsar_gas0' + end), 91), 'wind': jpg(pic('pulsar_4' + end), 91), 'sky': jpg(pic('pulsar_sky0' + end))}
def starbirth(end=''):
    d = {'sky': jpg(pic('starbirth_sky0' + end), 92)}
    if not end: d |= {'disk': jpg(pic('starbirth_gas0'), 92), 'jets': jpg(pic('starbirth_4'), 91), 'cover': half(np.load(os.path.join(RAW, 'starbirth_flow.npy')))}
    return d
def quasar(end=''):
    d = {'sky': jpg(pic('quasar_sky0_left')), 'lobe': jpg(pic('quasar_5_left'), 91)} if end else stream('', 'quasar'); return {**d, 'strip': jpg(pic('quasar_4'), 92)}
def ringed(end=''):
    # The rings from the inside out: how thick, how bright, how blue. Narrow ringlets, gaps, and a wide faint outside.
    n = 4096; r = np.linspace(1.18, 6.6, n); g = np.random.default_rng(11)
    def grain(s): a = gaussian_filter(g.standard_normal(n), s); return a / a.std()
    st = lambda a, b: np.clip((r - a) / (b - a), 0, 1) ** 2 * (3 - 2 * np.clip((r - a) / (b - a), 0, 1))
    fine = .45 * grain(26) + .40 * grain(9) + .30 * grain(3) + .20 * grain(1.2)
    main = st(1.24, 1.34) * (1 - st(2.30, 2.335)); mid = st(1.50, 1.56); a = main * np.clip(.24 + .52 * mid + .15 * fine, .03, .97)
    a *= 1 - .95 * st(2.015, 2.03) * (1 - st(2.095, 2.105)); a *= 1 - .8 * st(2.235, 2.24) * (1 - st(2.252, 2.258))
    wide = st(2.62, 3.1) * (1 - st(5.9, 6.5)); faint = wide * np.clip(.075 + .050 * grain(60) + .040 * grain(18) + .030 * grain(5) + .018 * grain(1.5), .004, .5)
    for at, w, k in ((2.55, .010, .45), (3.42, .014, .22), (3.50, .006, .34), (4.28, .020, .24), (4.36, .007, .42), (4.95, .006, .28), (5.62, .030, .20), (5.70, .008, .46), (5.78, .005, .30), (6.28, .010, .22)): faint = np.maximum(faint, k * np.exp(-((r - at) / w) ** 2))
    a = np.clip(a + faint * (1 - main), 0, 1); b = np.clip(.60 + .22 * mid * main + .10 * fine, .15, 1); c = np.clip(.45 + .22 * grain(40) + .10 * grain(8) + .25 * (1 - main), 0, 1)
    row = (np.dstack([a, b, c]) * 255 + .5).astype(np.uint8); d = {'sky': jpg(pic('ringed_sky0' + end)), 'rings': jpg(Image.fromarray(np.repeat(row.reshape(1, n, 3), 8, 0)), 97)}
    return d if end else {**d, 'globe': jpg(pic('ringed_4'), 91)}
WHOLE = ['pillars', 'redstar', 'quasar', 'starbirth', 'pulsar', 'remnant', 'ringed'] # no second object, no strip between
def aurora(): return {f'light{k}': jpg(pic(f'aurora_all{k}'), 90) for k in range(6)}
# What the laptop shows, and what both displays need for the stream between them.
LEFT = {'blackhole': lambda: stream('_left'), 'nebula': lambda: clouds('_left'), 'galaxy': lambda: {'sky': jpg(pic('galaxy_sky0_left'))},
        'aurora': lambda: {f'light{k}': jpg(pic(f'aurora_all{k}_left'), 90) for k in range(6)}}
def write(n, name, d):
    out = os.path.join(HERE, '..', 'src', 'data', n + '.js'); os.makedirs(os.path.dirname(out), exist_ok=True)
    open(out, 'w').write(f'// Written by bake/pack.py\nwindow.{name} = ' + json.dumps(d) + ';\n'); print(n, round(os.path.getsize(out) / 1e6, 1), 'MB')
if __name__ == '__main__':
    n = sys.argv[1]
    if n in WHOLE: write(n, 'DATA', globals()[n]()); write(n + '-left', 'DATA_LEFT', globals()[n]('_left')); write(n + '-two', 'DATA_TWO', {})
    else:
        k = ['blackhole', 'nebula', 'galaxy', 'aurora'].index(n)
        if len(sys.argv) < 3: write(n, 'DATA', globals()[n]())
        write(n + '-left', 'DATA_LEFT', LEFT[n]()); write(n + '-two', 'DATA_TWO', {'strip': jpg(pic(f'extras_{20 + k}'), 92), 'thing': jpg(pic(f'extras_{10 + k}'), 93)})
