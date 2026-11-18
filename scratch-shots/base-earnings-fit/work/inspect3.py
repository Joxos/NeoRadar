import json, glob, os
from collections import Counter

DUMP = r'D:\source\dsh\NeoApeRadar\scratch-shots\formula-fit\dump'
files = sorted(f for f in glob.glob(os.path.join(DUMP, '*.json')) if not f.endswith('.meta.json'))
tot = pos = botname = 0
for f in files:
    d = json.load(open(f, encoding='utf-8'))
    ppi = d['playersPublicInfo']
    meta = json.load(open(f.replace('.json', '.meta.json'), encoding='utf-8'))
    n = len(ppi)
    p = sum(1 for k in ppi if int(k) > 0)
    bn = sum(1 for k, v in ppi.items() if str(v[1]).startswith('IDS_'))
    tot += n; pos += p; botname += bn
    print(os.path.basename(f)[:40], 'mode', meta.get('gameMode'), meta.get('gameType'), 'n', n, 'pos', p, 'IDSname', bn)
print('TOTAL', tot, pos, botname)
