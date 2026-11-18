import json, glob, os
from collections import Counter, defaultdict

DUMP = r'D:\source\dsh\NeoApeRadar\scratch-shots\formula-fit\dump'
files = sorted(f for f in glob.glob(os.path.join(DUMP, '*.json')) if not f.endswith('.meta.json'))
cat = json.load(open(r'D:\source\dsh\NeoApeRadar\crates\infrastructure\resources\ships.json', encoding='utf-8'))['ships']

print('self rows vs private:')
tgt_missing = Counter(); tgt_hp0 = 0; tgt_hp = []
class_tier_counter = Counter()
for f in files:
    d = json.load(open(f, encoding='utf-8'))
    ppi = d['playersPublicInfo']; selfid = str(d['accountDBID'])
    me = ppi[selfid]
    p7 = d['privateDataList'][7]
    print(os.path.basename(f)[:15], 'raw', me[415], 'exp', me[416], 'p7', p7[3], 'ratio p7/raw', round(p7[3]/me[415], 3) if me[415] else None, 'credits', p7[0])
    for k, v in ppi.items():
        if int(k) > 0:
            inter = v[417] or {}
            for ek, t in inter.items():
                e = ppi.get(ek)
                if e is None:
                    tgt_missing['no_player'] += 1
                    continue
                hp = e[15] or 0
                tgt_hp.append(hp)
                if hp <= 0:
                    tgt_hp0 += 1
                sid = str(e[7])
                info = cat.get(sid)
                if info is None:
                    tgt_missing[sid] += 1
                    class_tier_counter[('UNK', 0)] += 1
                else:
                    class_tier_counter[(info['type'], info['tier'])] += 1
print('\ntarget missing', tgt_missing, 'hp0', tgt_hp0, 'hp range', min(tgt_hp), max(tgt_hp), 'n', len(tgt_hp))
print('target class/tier:', sorted(class_tier_counter.items()))
