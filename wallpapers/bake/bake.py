# Paints the pictures that the wallpapers play. Slow, and only needed after changing something in bake/.
# python bake.py blackhole gas 0 8   ->  which scene, which part, from which picture to which
import sys, base64, io, time, os
import numpy as np
from PIL import Image
from playwright.sync_api import sync_playwright
HERE = os.path.dirname(os.path.abspath(__file__)); RAW = os.path.join(HERE, 'raw'); os.makedirs(RAW, exist_ok=True)
def page(p, name, w, h, args):
    b = p.chromium.launch(args=['--use-gl=angle', '--ignore-gpu-blocklist', '--disable-gpu-watchdog'] + (['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] if os.name != 'nt' else []))
    html = os.path.join(RAW, f'_{name}.html')
    read = lambda f: open(os.path.join(HERE, f), encoding='utf8').read()
    open(html, 'w', encoding='utf8').write("<body style='margin:0;background:#000'><canvas id=c style='width:100vw;height:100vh;display:block'></canvas><script>" + (read('scenes/blackhole.js') + "</script><script>" if name == 'quasar' else '') + read(f'scenes/{name}.js') + "</script><script>" + read('engine.js') + "</script>")
    pg = b.new_page(viewport={'width': w, 'height': h}); pg.set_default_timeout(3600000)
    pg.on('console', lambda m: print(m.text[:600]) if 'Driver' not in m.text else None)
    pg.goto('file:///' + html.replace(os.sep, '/').lstrip('/') + '?still=1&' + args); pg.wait_for_function('window.READY||document.body.className', timeout=240000); assert pg.evaluate('!!window.READY'), 'the scene does not compile'; return pg
def picture(pg, n, out):
    for _ in range(n): pg.evaluate('more(1)&&1')
    pg.screenshot(path=os.path.join(RAW, out + '.png')); print(out, flush=True)
def numbers(pg, n, w, h, out):
    for _ in range(n): pg.evaluate('more(1)&&1')
    np.save(os.path.join(RAW, out), np.frombuffer(base64.b64decode(pg.evaluate('grab()')), np.float32).reshape(h, w, 4)); print(out, flush=True)
if __name__ == '__main__':
    name, part = sys.argv[1:3]; a, b = (int(x) for x in sys.argv[3:5]) if len(sys.argv) > 4 else (0, 1)
    W, H = (int(x) for x in os.environ.get('SIZE', '2560x1440').split('x')); N = int(os.environ.get('SAMPLES', '24'))
    # The laptop's part of the scene (see DESK in src/engine.js), with a small margin for the sway.
    LEFT = os.environ.get('LEFT') == '1'; end = '_left' if LEFT else ''; where = '&win=1.0240,0.5906,-2.8346,-0.4103' if LEFT else ''
    if LEFT: W, H = (820, 473) if os.environ.get('DRAFT') else (1640, 946)
    if part == '4' and name in ('quasar', 'ringed'): where = '&win=1.777778,1,0,0' # a map, and not a view
    STEP = {'blackhole': 3.0, 'quasar': 3.0, 'aurora': 8.0, 'redstar': 10.0, 'galaxy': 28.125}.get(name, 0)
    with sync_playwright() as p:
        if part == 'flow': numbers(page(p, name, 640, 360, 't=30&layer=3&cells=1' + where), 12, 640, 360, f'{name}_flow{end}')
        elif part.isdigit(): picture(page(p, name, W, H, f't=30&cap=2e7&layer={part}' + where), N, f'{name}_{part}{end}')
        else:
            pg = page(p, name, W, H, f"layer={ {'gas':1,'sky':2,'all':0}[part] }&t=30&cap=2e7" + where)
            for k in range(a, b):
                if part == 'gas' or STEP: pg.evaluate(f'at({k * STEP})')
                s = time.time(); picture(pg, N, f'{name}_{part}{k}{end}'); print(round(time.time() - s), 's', flush=True)
