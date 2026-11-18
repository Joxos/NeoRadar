import pandas as pd, numpy as np
pd.set_option('display.width', 250)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
df['is_BB'] = (df.self_class == 'BB').astype(float)
df['is_CA'] = (df.self_class == 'CA').astype(float)
df['is_DD'] = (df.self_class == 'DD').astype(float)
df['is_CV'] = (df.self_class == 'CV').astype(float)
r = df[df.pve == 0].copy()


def fit(d, feats, target='raw_exp'):
    X = np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])
    y = d[target].to_numpy(float)
    c, *_ = np.linalg.lstsq(X, y, rcond=None)
    yh = X @ c
    r2 = 1 - np.sum((y - yh) ** 2) / np.sum((y - y.mean()) ** 2)
    print('R2 in %.4f' % r2)
    for f, v in zip(['const'] + feats, c):
        print(f'  {f:14s} {v:12.5f}')
    return c


print('=== share by class (no total) ===')
fit(r, ['share_BB', 'share_CA', 'share_DD', 'share_CV', 'share_SS', 'kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won'])
print('\n=== share by class, kills excluded ===')
fit(r, ['share_BB', 'share_CA', 'share_DD', 'share_CV', 'share_SS', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won'])
print('\n=== dmg by class, no kills ===')
fit(r, ['dmg_BB', 'dmg_CA', 'dmg_DD', 'dmg_CV', 'dmg_SS', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won'])
print('\n=== share by tier 5-11, no total ===')
fit(r, [f'share_t{t}' for t in range(5, 12)] + ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won'])
print('\n=== dmg by tier 5-11, no total ===')
fit(r, [f'dmg_t{t}' for t in range(5, 12)] + ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won'])

print('\n=== self tier groups: share coeff by target tier rel ===')
r['rel_hi'] = r.dmg_high / r.dmg_high.replace(0, np.nan)  # placeholder
print(r.groupby('self_tier')[['raw_exp', 'damage', 'share_total', 'kills']].mean().round(1).to_string())

print('\n=== per-battle residual of basic share model ===')
feats = ['share_total', 'kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']
X = np.column_stack([np.ones(len(r))] + [r[f].to_numpy(float) for f in feats])
y = r.raw_exp.to_numpy(float)
c, *_ = np.linalg.lstsq(X, y, rcond=None)
r['resid'] = y - X @ c
g = r.groupby(['battle_idx', 'won']).agg(n=('raw_exp', 'size'), raw_mean=('raw_exp', 'mean'), resid_mean=('resid', 'mean'), dmg=('damage', 'mean'), share=('share_total', 'mean'))
print(g.round(1).to_string())

print('\n=== PvE only ===')
p = df[df.pve == 1]
print(p[['raw_exp', 'damage', 'share_total', 'kills']].corr().round(3).to_string())
fit(p, ['damage', 'kills', 'share_total', 'alive'])
fit(p, ['share_total', 'kills', 'alive'])
print(p.groupby('battle_idx')[['raw_exp', 'damage', 'share_total', 'kills', 'alive']].mean().round(1).to_string())

print('\n=== all with pve interactions ===')
df['pve_damage'] = df.pve * df.damage / 1000
df['pve_share'] = df.pve * df.share_total
base = ['damage', 'kills', 'cap', 'defence', 'scouting', 'planes', 'potential', 'alive', 'life', 'won']
fit(df, base + ['pve', 'pve_damage'])
fit(df, base + ['pve', 'pve_share'])

print('\n=== kill decomposition random ===')
# per-target shares by killed/survived
PAR = None
