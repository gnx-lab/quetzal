"""Build an offline HTML and Markdown sales/architecture report from local inputs."""
import argparse
from base64 import b64encode
import html,json,re
from pathlib import Path
from shutil import copyfile

root=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--check', action='store_true', help='Check layout and generated files without rewriting them')
parser.add_argument('--export', type=Path, help='Copy only public site files to a new directory')
args=parser.parse_args()
if args.check:
    for path in root.parent.rglob('*'):
        if path.is_file() and not path.is_relative_to(root) and path.suffix != '.md':
            parser.error(f'Only Markdown belongs outside docs/local: {path.relative_to(root.parent)}')

def text(path):
    return (root/path).read_text(encoding='utf-8')

load=lambda n:json.loads(text('data/'+n))
d=load('product.json'); snap=load('snapshot.json'); metrics=load('metrics.json'); release=load('release.json')
d['snapshot']=snap
e=lambda v:html.escape(str(v),quote=True)
base='https://github.com/mayas-alas/quetzal/blob/'+snap['commit']+'/'
def link(path,label='Source ↗'):return f'<a href="{e(base+path)}" target="_blank" rel="noopener noreferrer">{e(label)}</a>'
def article(num,title,body,cls=''):return f'<article class="{cls}"><span class="eyebrow">{e(num)}</span><h3>{e(title)}</h3><p>{e(body)}</p></article>'
def layer(l):return f'<span id="layerName" class="eyebrow">{e(l["name"])}</span><h3 id="layerTitle">{e(l["title"])}</h3><p id="layerBody">{e(l["body"])}</p><div class="limit"><span class="eyebrow">BOUNDARY & LIMIT</span><p id="layerBoundary">{e(l["boundary"])}</p></div><a id="layerSource" class="text-link" href="{e(base+l["source"])}" target="_blank" rel="noopener noreferrer">Inspect source ↗</a>'
releases=release['packages']
maxsize=max(r['bytes'] for r in releases)
sourcepaths=['README.md','docs/architecture.md','apps/runtime/README.md','apps/access/README.md','.github/workflows/ci.yml','.github/workflows/offline.yml','scripts/package.py']
parts={
'VERSION':e(release['version']),
'LOGO':'data:image/png;base64,'+b64encode((root/'logo.png').read_bytes()).decode('ascii'),
'NAV':''.join(f'<a href="#{e(id)}"{ " aria-current=\"location\"" if i==0 else ""}><span>{i+1:02}</span>{e(label)}</a>' for i,(id,label) in enumerate(d['chapters'])),
'STATS':''.join(f'<div class="stat"><strong>{e(a)}</strong><span>{e(b)}</span></div>' for a,b in [(len(d['features']),'Documented capabilities'),(len(releases),'Published platform packages'),('300s','Temporary host approval'),('1','Initial workload type')]),
'HIGHLIGHTS':''.join(article(*h,'highlight') for h in d['highlights']),
'FILTERS':''.join(f'<button type="button" data-filter="{e(cat)}" aria-pressed="{str(cat=="All").lower()}">{e(cat)}</button>' for cat in ['All',*dict.fromkeys(f['category'] for f in d['features'])]),
'FEATURES':''.join(f'<article class="feature" data-category="{e(f["category"])}"><span class="eyebrow">{e(f["category"])}</span><h3>{e(f["name"])}</h3><p class="benefit">{e(f["benefit"])}</p><p>{e(f["description"])}</p><div class="feature-foot"><span>{e(f["status"])}</span>{link(f["source"])}</div></article>' for f in d['features']),
'INITIAL_LAYER':layer(d['layers'][0]),
'JOURNEY':''.join(article(f'{i+1:02}',a,b) for i,(a,b) in enumerate([('Provision','Create a dedicated session.'),('Execute','Run an agent or operator task.'),('Govern','Apply policy and decide exceptions.'),('Intervene','Open the same running desktop.'),('Preserve','Stop, snapshot or restore state.')])),
'VPN_BUTTONS':''.join(f'<button type="button" data-vpn="{i}" aria-pressed="{str(i==0).lower()}">{e(v["title"])}</button>' for i,v in enumerate(d['vpn_scenarios'])),
'VPN_BODY':e(d['vpn_scenarios'][0]['body']),'VPN_LIMIT':e(d['vpn_scenarios'][0]['limit']),
'CASES':''.join(f'<article class="case"><span class="eyebrow">{e(c["index"])} / {e(c["scope"])}</span><h3>{e(c["name"])}</h3><div class="buyer">{e(c["buyer"])}</div><dl>'+''.join(f'<dt>{k}</dt><dd>{e(c[v])}</dd>' for k,v in [('Problem','problem'),('Quetzal approach','approach'),('Measure in pilot','measure')])+'</dl></article>' for c in d['cases']),
'RELEASES':''.join(f'<div class="release-row"><span>{e(r["platform"])}</span><div class="bar" aria-hidden="true"><i style="width:{100*int(r["bytes"])/maxsize:.4f}%"></i></div><strong>{int(r["bytes"])/2**20:.2f} MiB</strong></div>' for r in releases),
'PROOF':''.join(article(p['label'],p['title'],p['body'],'proof') for p in d['proof']),
'GATES':''.join(f'<div class="gate"><span class="eyebrow">{e(n)}</span><div><strong>{e(title)}</strong><p>{e(body)}</p></div></div>' for n,title,body in [('P0','Host privilege & identity','Separate privileged execution and administrative credentials; validate authorization and negative access tests.'),('P0','Live isolation & egress','Prove two sessions, denied destinations, time-bound approval and behavior of existing streams.'),('P0','Lifecycle & service withdrawal','Recover from partial failures; verify service revocation and operation across two real networks.'),('P1','Delivery provenance & observability','Strengthen signing, reproducibility, retention and diagnostics. Activity history is not immutable compliance evidence.')]),
'SOURCES':''.join(link(p,p) for p in sourcepaths),
'ROADMAP':''.join(f'<article><span class="eyebrow">{e(r["stage"])} · {e(r["status"])}</span><h3>{e(r["title"])}</h3><p>{e(r["body"])}</p><div class="limit"><span class="eyebrow">EVIDENCE GATE</span><p>{e(r["gate"])}</p></div></article>' for r in d['roadmap']),
'PILOT':''.join(article(*p) for p in d['pilot']), 'PITCH_ES':e(d['commercial']['pitch_es']),
'DATA':json.dumps(d,ensure_ascii=False,separators=(',',':')).replace('<','\\u003c')}
page=text('src/index.template.html').replace('/*__CSS__*/',text('brand.css')+text('src/style.css')).replace('/*__JS__*/',text('theme.js')+text('src/app.js'))
page=re.sub(r'\{\{([A-Z_]+)\}\}',lambda m:parts[m[1]],page)
assert not re.search(r'\{\{[A-Z_]+\}\}',page)
md=['# Quetzal / Project 360°','',f'**{d["brand"]["category"].title()} — {d["brand"]["headline"]}**','',d['brand']['subhead'],'',d['brand']['positioning'],'',f'Current release: [{release["version"]}](https://github.com/mayas-alas/quetzal/releases/tag/v{release["version"]}). Historical review: {snap["date"]} · [{snap["commit"][:7]}](https://github.com/mayas-alas/quetzal/tree/{snap["commit"]}) · reference release `{snap["version"]}`. Not a production certification.','', '## 01 · Commercial highlights','']
for n,t,b in d['highlights']:md.extend([f'### {n} / {t}',b,''])
md.extend(['## 02 · Feature portfolio','','| Capability | Benefit | Scope / evidence |','|---|---|---|'])
for f in d['features']:md.append(f'| **{f["name"]}** · {f["category"]} | {f["benefit"]} | {f["description"]} [{f["status"]}]({base+f["source"]}) |')
md.extend(['','## 03 · Architecture','','Interaction → Control → Execution → Network policy. Connectivity is an independent service path, not a replacement for egress policy.',''])
for l in d['layers']:md.extend([f'### {l["name"]}',l['body'],'',f'**Boundary:** {l["boundary"]} [Source]({base+l["source"]})',''])
md.extend(['## 04 · Private service access','','Trusted devices connect to selected services, not to an entire device or subnet.',''])
for v in d['vpn_scenarios']:md.extend([f'### {v["title"]}',v['path'],'',v['body'],'',f'**Limit:** {v["limit"]}',''])
md.extend(['## 05 · Market applications',''])
for c in d['cases']:md.extend([f'### {c["name"]} — {c["buyer"]}',f'Problem: {c["problem"]}', '',f'Approach: {c["approach"]}', '',f'Pilot measurement: {c["measure"]} ({c["scope"]}).',''])
md.extend(['## 06 · Deployment','','Only Linux x86_64 is a host (KVM required); the remaining three platform packages are clients only. Guest defaults: 2 vCPU, 2560 MiB. Offline installation requires prepared system prerequisites and inputs. It does not make internet services offline.','', '| Platform | Published package size |','|---|---:|'])
for r in releases:md.append(f'| {r["platform"]} | {int(r["bytes"])/2**20:.2f} MiB |')
md.extend(['','## 07 · Proof & trust',''])
for p in d['proof']:md.extend([f'**{p["label"]} — {p["title"]}.** {p["body"]}',''])
md.extend(['## 08 · Proof-led roadmap',''])
for r in d['roadmap']:md.extend([f'### {r["stage"]} / {r["title"]} ({r["status"]})',r['body'],'',f'**Gate:** {r["gate"]}',''])
md.extend(['Exploratory: AI workload diversity, distributed edge, cryptographic agility (no PQC claim), and blockchain administration (no chain runtime or wallet custody claim).','', '## 09 · Early-access pilot proposal',''])
for n,t,b in d['pilot']:md.extend([f'**{n} / {t}.** {b}',''])
md.extend([d['commercial']['note'],'','## Resumen ejecutivo',d['commercial']['pitch_es'],'','## Method & evidence','',f'{metrics["files"]} tracked blobs; {metrics["rust_files"]} Rust files; {metrics["sampled_files"]} sampled code files and {metrics["sampled_physical_lines"]:,} physical lines. These are not coverage or full code LOC. Original evidence is included under `evidence/`; technical dependency names in the annex are retained for traceability, not used as commercial brands. No new repository access or live workload testing was performed for this design revision.'])
for path, content in ((root/'index.html', page), (root.parent/'PRODUCT-360.md', '\n'.join(md)+'\n')):
    expected=content.encode('utf-8')
    if args.check:
        if not path.is_file() or path.read_bytes() != expected:
            parser.error(f'{path.name} is out of date; run python docs/local/build.py')
    else:
        path.write_bytes(expected)

if args.export:
    args.export.mkdir(parents=True)
    for name in ('index.html', 'architecture.html', 'quetzal.html', 'logo.png', 'brand.css', 'theme.js'):
        copyfile(root/name, args.export/name)
    print(f'Exported public site to {args.export}')

operation='Checked' if args.check else 'Built'
print(f'{operation} {len(page.encode()):,} bytes; {len(d["chapters"])} chapters; {len(d["features"])} features; {len(releases)} packages')
