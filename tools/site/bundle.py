#!/usr/bin/env python3
"""The whole site as one HTML file that needs nothing else: bundle.py OUT.html. A page is #NAME, a place on it #NAME/ID."""
import base64, mimetypes, re, sys
from pathlib import Path

SITE = Path(__file__).resolve().parent.parent.parent / 'site'
PAGES = ['index', 'proofs', 'performance', 'network', 'dynamic', 'adoption', 'appendix']
data = lambda p: f'data:{mimetypes.guess_type(p.name)[0] or "font/woff2"};base64,{base64.b64encode(p.read_bytes()).decode()}'

def main():
    text = {p: (SITE / f'{p}.html').read_text() for p in PAGES}
    first = text['index']
    css = (SITE / 'assets/stone.css').read_text()
    shipped = lambda face: all((SITE / 'assets' / f).exists() for f in re.findall(r'url\("([^"]+)"\)', face))
    css = re.sub(r'@font-face \{[^}]*\}', lambda m: m[0] if shipped(m[0]) else '', css)
    css = re.sub(r'url\(["\']?(?!data:)([^)"\']+)["\']?\)', lambda m: f'url({data((SITE / "assets" / m[1]).resolve())})', css)
    head_css = re.search(r'<link rel="stylesheet"[^>]*><style>(.*?)</style>', first, re.S)[1]
    header = re.search(r'<header class="site">.*?</header>', first, re.S)[0]
    footer = re.search(r'<footer>.*?</footer>', first, re.S)[0]
    def link(t, page):
        t = re.sub(r'href="(\w+)\.html#([\w-]+)"', r'href="#\1/\2"', t)
        t = re.sub(r'href="(\w+)\.html"', r'href="#\1"', t)
        return re.sub(r'href="#([\w-]+)"', lambda m: m[0] if m[1] in PAGES else f'href="#{page}/{m[1]}"', t)
    body = ''
    for p in PAGES:
        inner = text[p].split('</header>', 1)[1].split('<footer>', 1)[0]
        inner = re.sub(r'<script src="assets/([^"]+)"></script>', lambda m: '<script>' + (SITE / 'assets' / m[1]).read_text().replace('</script', '<\\/script') + '</script>', link(inner, p))
        if p != 'index': inner = re.sub(r'(<h[1-6][^>]*) id="([\w-]+)"', rf'\1 id="{p}--\2"', inner)
        body += f'<main data-page="{p}"{"" if p == "index" else " hidden"}>{inner}</main>\n'
    header = link(header, 'index').replace(' aria-current=page', '').replace('src="assets/logo.png"', f'src="{data(SITE / "assets/logo.png")}"')
    router = '''<script>(function(){var ms=[].slice.call(document.querySelectorAll('main[data-page]'));
function go(){var h=location.hash.slice(1).split('/'),m=ms.find(function(x){return x.dataset.page===h[0]})||ms[0],p=m.dataset.page;
ms.forEach(function(x){x.hidden=x!==m});
document.querySelectorAll('nav a').forEach(function(a){a.getAttribute('href')==='#'+p?a.setAttribute('aria-current','page'):a.removeAttribute('aria-current')});
if(p==='index')window.dispatchEvent(new Event('resize'));
var t=h[1]&&(document.getElementById(p+'--'+h[1])||document.getElementById(h[1]));t?t.scrollIntoView():window.scrollTo(0,0)}
window.addEventListener('hashchange',go);go()})()</script>'''
    out = f'''<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>rattle-ssz: SSZ with a proof</title><link rel="icon" type="image/png" href="{data(SITE / "assets/favicon.png")}"><style>{css}</style><style>{head_css}
main[hidden]{{display:none}}</style></head>
<body><div class="page">{header}
{body}{footer}
</div>{router}</body></html>'''
    left = re.findall(r'(?:src|href)="(?!https?:|data:|#)[^"]*"', re.sub(r'<script>.*?</script>', '', out, flags=re.S))
    assert not left, left[:5]
    Path(sys.argv[1]).write_text(out)

if __name__ == '__main__':
    main()
