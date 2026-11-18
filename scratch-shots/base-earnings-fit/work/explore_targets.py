import json, glob, os
from collections import Counter, defaultdict
import numpy as np, pandas as pd

DUMP = r'D:\source\dsh\NeoApeRadar\scratch-shots\formula-fit\dump'
files = sorted(f for f in glob.glob(os.path.join(DUMP, '*.json')) if not f.endswith('.meta.json'))
PARENTS = [49,50,51,52,53,54,55,56,57,58,59,60,61,65,66,70,71,72,73,74,75,76,80,84,85,86,87,88,89,90,91,92,94]
cat = json.load(open(r'D:\source\dsh\NeoApeRadar\crates\infrastructure\resources\ships.json', encoding='utf-8'))['ships']
CM = {"Battleship":"BB","Cruiser":"CA","Destroyer":"DD","AirCarrier":"CV","Submarine":"SS"}

rows = []
for f in files:
    d = json.load(open(f, encoding='utf-8'))
    ppi = d['playersPublicInfo']
    meta = json.load(open(f.replace('.json','.meta.json'), encoding='utf-8'))
    pve = meta.get('gameType') == 'EventBattle'
    for acc, p in ppi.items():
        if int(acc) <= 0: continue
        info = cat.get(int(p[7]))
        st = info['tier'] if info else 0
        for ek, t in (p[417] or {}).items():
            e = ppi.get(str(ek))
            if e is None: continue
            dmg = sum(t[i] for i in PARENTS)
            hp = e[15] or 0
            einfo = cat.get(int(e[7]))
            rows.append(dict(battle=os.path.basename(f)[:15], pve=int(pve), self_tier=st,
                             self_class=CM.get(info['type'],'UNK') if info else 'UNK',
                             enemy_hp=hp, dmg=dmg, share=dmg/hp if hp else np.nan,
                             killed=bool(t[2]),
                             etier=einfo['tier'] if einfo else 0,
                             eclass=CM.get(einfo['type'],'UNK') if einfo else 'UNK'))
td = pd.DataFrame(rows)
print('target rows', len(td))
print(td.groupby('pve')['share'].describe().round(3).to_string())
print('\nshare>1 by pve', td.groupby('pve')['share'].apply(lambda s: (s>1).sum()).to_dict())
print(td[td.share>1.01].nlargest(10,'share')[['battle','pve','self_class','enemy_hp','dmg','share','killed','eclass','etier']].to_string())
print('\nrandom share quantiles', td[td.pve==0].share.quantile([0,.5,.9,.99,1]).round(3).to_dict())
print('\nkilled rows with share<0.99', ((td.killed)&(td.share<0.99)).sum(), 'of', td.killed.sum())
print('not killed rows with share>0.99', ((~td.killed)&(td.share>0.99)).sum(), 'of', (~td.killed).sum())
print('\nrandom: hp by class')
print(td[td.pve==0].groupby('eclass').agg(n=('hp','size'), hp_mean=('enemy_hp','mean'), dmg=('dmg','sum'), share=('share','sum')).round(1).to_string())
