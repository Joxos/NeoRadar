import pandas as pd, numpy as np
pd.set_option('display.width', 260)
cd = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\credits_build.csv')
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
# attach self detailed features from dataset
selfdf = df[df.is_self == 1].copy()
print('credits describe')
print(cd.describe().round(0).to_string())
print('\ncredits by pve/won')
print(cd.groupby(['pve', 'won']).agg(n=('init_credits', 'size'), credits=('init_credits', 'mean'), raw=('raw_exp', 'mean'), dmg=('damage', 'mean'), share=('share_total', 'mean'), kills=('kills', 'mean')).round(0).to_string())
print('\ncredits/raw ratio')
print(cd.groupby(['pve', 'won']).apply(lambda g: (g.init_credits / g.raw_exp).describe().round(1)).to_string())
print('\ncorr')
cols = ['init_credits', 'raw_exp', 'damage', 'share_total', 'kills', 'cap', 'defence', 'scouting', 'planes', 'potential', 'alive', 'life', 'won', 'pve', 'self_tier']
print(cd[cols].corr().round(3).to_string())

print('\nall rows raw credits')
print(cd[['battle_idx', 'pve', 'won', 'self_class', 'self_tier', 'init_credits', 'raw_exp', 'damage', 'share_total', 'kills', 'cap']].to_string())
