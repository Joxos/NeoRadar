import json, glob, os
from collections import Counter

DUMP = r'D:\source\dsh\NeoApeRadar\scratch-shots\formula-fit\dump'
files = sorted(f for f in glob.glob(os.path.join(DUMP, '*.json')) if not f.endswith('.meta.json'))
d = json.load(open(files[0], encoding='utf-8'))
ppi = d['playersPublicInfo']
for k, v in ppi.items():
    if v[417]:
        print('player', k, 'name', v[1], 'raw', v[415], 'exp', v[416])
        inter = v[417]
        print('interactions type', type(inter), 'len', len(inter))
        kk = list(inter)[0]
        print('enemy key', repr(kk), 'value len', len(inter[kk]))
        print('enemy row sample', inter[kk][:10])
        print('enemy row 238 non-zero indices:', [(i, x) for i, x in enumerate(inter[kk]) if x not in (0, 0.0, '', None, [], {})][:40])
        break

# target ship ids / max health
print('\nall players: key,name,team,shipid,hp,alive,lt,raw,exp,damage,intertype')
for k, v in list(ppi.items())[:8]:
    print(k[:14], repr(v[1])[:24], v[6], v[7], v[15], v[21], v[22], v[415], v[416], v[438], type(v[417]).__name__, len(v[417]) if hasattr(v[417], '__len__') else '')

# ships catalog
cat = json.load(open(r'D:\source\dsh\NeoApeRadar\crates\infrastructure\resources\ships.json', encoding='utf-8'))
print('\ncatalog keys', list(cat.keys())[:5], 'n ships', len(cat['ships']))
sid = list(cat['ships'])[0]
print('sample', sid, cat['ships'][sid])
missing = Counter()
for f in files[:1]:
    dd = json.load(open(f, encoding='utf-8'))
    for k, v in dd['playersPublicInfo'].items():
        if int(k) > 0:
            if str(v[7]) not in cat['ships']:
                missing[int(v[7])] += 1
print('missing ids', missing)
