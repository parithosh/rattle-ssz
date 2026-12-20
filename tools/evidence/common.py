"""Shared page shell for the rattle-ssz visuals: Stone theme (parithosh/design-language-collection), self-contained."""
import base64, html

FONT_DIR = '/tmp/dl/assets/fonts'

def font_face(weight):
    data = base64.b64encode(open(f'{FONT_DIR}/outfit-latin-{weight}-normal.woff2', 'rb').read()).decode()
    return f'@font-face{{font-family:"Outfit";font-weight:{weight};src:url(data:font/woff2;base64,{data}) format("woff2")}}'

# Stone tokens, Limestone (light) and Slate (dark), from tokens/stone.json.
STONE = """
:root{--s-fg:#1f2422;--s-muted:#606a66;--s-line:#dcdfd7;--s-line-strong:#cdd0c7;--s-surface:#ebece6;--s-sunken:#e4e6e0;
--s-accent:#3e6c63;--s-highlight:#8a5530;--s-signal:#b8392c;--s-success:#506a3a;--s-warning:#716029;--s-info:#446184}
:root[data-mode=dark]{--s-fg:#d0d5d1;--s-muted:#828c88;--s-line:#262b29;--s-line-strong:#343a38;--s-surface:#121514;--s-sunken:#0e1110;
--s-accent:#91bfb3;--s-highlight:#d6a07a;--s-signal:#f0806f;--s-success:#a6bf93;--s-warning:#c7bd88;--s-info:#94b0d2}
body{font-family:"Outfit",system-ui,-apple-system,"Segoe UI",sans-serif;color:var(--s-fg);font-weight:400;font-size:13px;line-height:20px}
.mono{font-family:"Commit Mono",ui-monospace,SFMono-Regular,Menlo,monospace;font-size:11px}
.muted{color:var(--s-muted)} .num{font-variant-numeric:tabular-nums}
h1{font-size:20px;line-height:26px;font-weight:600;margin:0 0 4px;text-wrap:balance}
.sub{color:var(--s-muted);font-size:12px;margin:0 0 20px;text-wrap:pretty;max-width:70ch}
.label{font-size:11px;font-weight:300;text-transform:uppercase;letter-spacing:.08em;color:var(--s-muted);margin:28px 0 10px}
.rule{border-top:1px solid var(--s-line)}
"""

MODE_JS = """{const c=getComputedStyle(document.documentElement).getPropertyValue('--background').trim();
const d=document.createElement('div');d.style.color=c||'#fff';document.body.appendChild(d);
const m=getComputedStyle(d).color.match(/\\d+(\\.\\d+)?/g)||[255,255,255];d.remove();
const l=(0.2126*m[0]+0.7152*m[1]+0.0722*m[2])/255;document.documentElement.dataset.mode=l<0.5?'dark':'light';}"""

def page(css, body, js=''):
    fonts = font_face(400) + font_face(600) + font_face(300)
    return (f'<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
            f'<style>{fonts}{STONE}{css}</style></head><body>{body}<script>{MODE_JS}{js}</script></body></html>')

esc = html.escape
