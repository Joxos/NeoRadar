import json, glob, os
import pandas as pd, numpy as np
DUMP = r'D:\source\dsh\NeoApeRadar\scratch-shots\formula-fit\dump'
files = sorted(f for f in glob.glob(os.path.join(DUMP, '*.json')) if not f.endswith('.meta.json'))
PARENTS = [49,50,51,52,53,54,55,56,57,58,59,60,61,65,66,70,71,72,73,74,75,76,80,84,85,86,87,88,89,90,91,92,94]
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
d = json.load(open(files[0], encoding='utf-8'))
ppi = d['playersPublicInfo']
for acc, p in ppi.items():
    if int(acc) <= 0 or not p[417]: continue
    inter = p[417]
    tot = sum(row[i] for row in inter.values() for i in PARENTS)
    print('acc', acc, 'damage', p[438], 'parent sum', tot)
    print('per-field totals:')
    for i in PARENTS:
        s = sum(row[i] for row in inter.values())
        if s: print(' ', i, s)
    break
row = df[df.account == int(acc)].iloc[0]
print('dataset row damage', row.damage)
print('weapon cols sum', sum(row[c] for c in df.columns if c.startswith('dmg_') and c not in ('dmg_air',) and not c.startswith('dmg_t') and not c.startswith('dmg_B') and not c.startswith('dmg_C') and not c.startswith('dmg_D') and not c.startswith('dmg_S') and not c.startswith('dmg_U') and not c.startswith('dmg_h') and not c.startswith('dmg_s') and not c.startswith('dmg_l') and not c.startswith('dmg_d') and not c.startswith('dmg_k')))
print(row[[c for c in df.columns if c.startswith('dmg_') and c not in ('dmg_air',) and not c.startswith('dmg_t') and not c.startswith('dmg_B') and not c.startswith('dmg_C') and not c.startswith('dmg_D') and not c.startswith('dmg_S') and not c.startswith('dmg_U') and not c.startswith('dmg_h') and not c.startswith('dmg_s') and not c.startswith('dmg_l') and not c.startswith('dmg_d') and not c.startswith('dmg_k')]].to_dict())
