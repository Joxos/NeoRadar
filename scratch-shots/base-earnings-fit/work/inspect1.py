import json, glob, os
from collections import Counter

DUMP = r'D:\source\dsh\NeoApeRadar\scratch-shots\formula-fit\dump'
files = sorted(glob.glob(os.path.join(DUMP, '*.json')))
files = [f for f in files if not f.endswith('.meta.json')]
print('n dumps', len(files))
p = files[0]
d = json.load(open(p, encoding='utf-8'))
ppi = d['playersPublicInfo']
print('playersPublicInfo type', type(ppi), 'len', len(ppi))
items = list(ppi.items())[:3]
for k, v in items:
    print('key', repr(k), type(k), 'value type', type(v), 'len', len(v) if hasattr(v, '__len__') else '')
print('\nkeys sample:', [k for k in list(ppi.keys())[:15]])
print('key types:', Counter(type(k).__name__ for k in ppi.keys()))
print('n key>0:', sum(1 for k in ppi if isinstance(k, int) and k > 0))
print('n key<=0:', sum(1 for k in ppi if isinstance(k, int) and k <= 0))
print('privateDataList len', len(d['privateDataList']), 'type', type(d['privateDataList']))
for i, v in enumerate(d['privateDataList']):
    if isinstance(v, (list, dict)) and len(v):
        print('privateDataList[%d]' % i, type(v).__name__, len(v), str(v)[:300])
print('\ncommonList', d['commonList'])
# first player full
k0 = list(ppi.keys())[0]
v0 = ppi[k0]
print('first player key', k0)
for i, x in enumerate(v0):
    if x not in (0, '', None, [], {}, 0.0):
        print(i, repr(x)[:100])
