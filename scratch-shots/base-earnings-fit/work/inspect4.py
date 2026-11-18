import json, glob, os
from collections import Counter, defaultdict

DUMP = r'D:\source\dsh\NeoApeRadar\scratch-shots\formula-fit\dump'
files = sorted(f for f in glob.glob(os.path.join(DUMP, '*.json')) if not f.endswith('.meta.json'))
PARENTS = [49,50,51,52,53,54,55,56,57,58,59,60,61,65,66,70,71,72,73,74,75,76,80,84,85,86,87,88,89,90,91,92,94]

cat = json.load(open(r'D:\source\dsh\NeoApeRadar\crates\infrastructure\resources\ships.json', encoding='utf-8'))['ships']

mismatch = 0; checked = 0; maxdiff = 0
kill_mismatch = 0
ratio_exp = []
private7 = []
wins = []
target_missing = Counter()
self_ships_missing = Counter()
hpzero = 0
for f in files:
    d = json.load(open(f, encoding='utf-8'))
    ppi = d['playersPublicInfo']
    meta = json.load(open(f.replace('.json', '.meta.json'), encoding='utf-8'))
    winner_team = d['commonList'][3]
    private7.append((os.path.basename(f)[:15], d['privateDataList'][7]))
    for k, v in ppi.items():
        inter = v[417] if len(v) > 417 else {}
        if inter:
            s = sum(t[pi] for t in inter.values() for pi in PARENTS)
            tot = v[438] or 0
            checked += 1
            diff = abs(s - tot)
            maxdiff = max(maxdiff, diff)
            if diff > 0.5:
                mismatch += 1
                if mismatch <= 5:
                    print('DMG MISMATCH', os.path.basename(f)[:20], k, 'sum', s, '438', tot)
            # kills
            kk = sum(1 for t in inter.values() if t[2])
            if kk != (v[32] or 0):
                kill_mismatch += 1
                if kill_mismatch <= 5:
                    print('KILL MISMATCH', os.path.basename(f)[:20], k, 'from inter', kk, '32', v[32])
        if int(k) > 0:
            wins.append((int(k), v[6], winner_team, v[415], v[416], os.path.basename(f)))
            if str(v[7]) not in cat:
                self_ships_missing[str(v[7])] += 1
print('inter sum checked', checked, 'mismatch', mismatch, 'maxdiff', maxdiff)
print('kill mismatch', kill_mismatch)

print('\nprivateDataList[7] per battle:')
for x in private7:
    print(x)
print('\nmissing self ship ids', self_ships_missing)

# exp ratio
bad = 0
for acc, team, wteam, raw, exp, fn in wins:
    if team == wteam:
        if abs(exp - raw * 1.5) > 2:
            bad += 1
            if bad <= 6:
                print('ratio odd', fn[:16], acc, raws := raw, exp, exp / raw if raw else None)
    else:
        if exp != raw:
            bad += 1
            if bad <= 6:
                print('loss ratio odd', fn[:16], acc, raw, exp)
print('exp/raw anomalies', bad, 'of', len(wins))

# game types for mode 11/15
print('\nmode details:')
for f in files:
    meta = json.load(open(f.replace('.json', '.meta.json'), encoding='utf-8'))
    d = json.load(open(f, encoding='utf-8'))
    if d['commonList'][12] in (11, 15):
        print(os.path.basename(f)[:24], 'mode', d['commonList'][12], meta.get('gameType'), meta.get('name'), meta.get('matchGroup'), meta.get('scenario'), len(d['playersPublicInfo']))
