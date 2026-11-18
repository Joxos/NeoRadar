import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
df['share_unk'] = df.share_total - df.share_known
for c in ['BB', 'CA', 'DD', 'CV', 'SS']:
    df['is_' + c] = (df.self_class == c).astype(float)
r = df[df.pve == 0].copy().reset_index(drop=True)
BASE = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def fit(d, feats):
    X = design(d, feats); y = d.raw_exp.to_numpy(float)
    c, *_ = np.linalg.lstsq(X, y, rcond=None)
    return c, X @ c


def lobo_fe(d, feats, use_fe=False):
    y = d.raw_exp.to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        Xtr = design(d[tr], feats); Xte = design(d[~tr], feats)
        if use_fe:
            dums_tr = pd.get_dummies(d.loc[tr, 'battle_idx'], prefix='b').to_numpy(float)
            dums_te = np.zeros((int((~tr).sum()), dums_tr.shape[1]))
            Xtr = np.column_stack([Xtr, dums_tr])
            Xte = np.column_stack([Xte, dums_te])
        c, *_ = np.linalg.lstsq(Xtr, y[tr], rcond=None)
        yh[~tr] = Xte @ c
    res = y - yh
    return 1 - np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res))


feats_class = ['share_total', 'share_diff_w', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE
print('=== class dummies robustness ===')
print('no FE:', lobo_fe(r, feats_class, False))
print('battle FE:', lobo_fe(r, feats_class, True))

c, yh = fit(r, feats_class)
r['resid'] = r.raw_exp - yh
print('\nmean residual by self class (share model w/o class):')
c2, yh2 = fit(r, ['share_total', 'share_diff_w', 'self_tier'] + BASE)
r['resid2'] = r.raw_exp - yh2
print(r.groupby('self_class').agg(n=('resid2', 'size'), resid2=('resid2', 'mean'), raw=('raw_exp', 'mean'), share=('share_total', 'mean')).round(1).to_string())

print('\nclass effect with battle FE (within-battle):')
# demean by battle for y and features, fit class + performance
cols = ['raw_exp'] + ['share_total', 'share_diff_w', 'self_tier', 'kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']
g = r.groupby('battle_idx')[cols].transform('mean')
dm = r[cols] - g
dm['is_BB'] = r.is_BB; dm['is_CA'] = r.is_CA; dm['is_DD'] = r.is_DD; dm['is_CV'] = r.is_CV
X = np.column_stack([np.ones(len(dm))] + [dm[f].to_numpy(float) for f in ['share_total', 'share_diff_w', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV', 'kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']])
y = dm.raw_exp.to_numpy(float)
cc, *_ = np.linalg.lstsq(X, y, rcond=None)
for f, v in zip(['const'] + ['share_total', 'share_diff_w', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV', 'kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won'], cc):
    print(f'  {f:14s} {v:11.4f}')

print('\n=== raw_exp by self ship (tier 10 BB/CA/DD) ===')
r['ship_en'] = r.self_ship_en
print(r[r.self_tier == 10].groupby(['self_class', 'ship_en']).agg(n=('raw_exp', 'size'), raw=('raw_exp', 'mean'), share=('share_total', 'mean'), dmg=('damage', 'mean')).round(1).to_string())

print('\n=== share_total vs class per tier ===')
r['tier_grp'] = np.where(r.self_tier <= 6, '6-', np.where(r.self_tier <= 8, '8', '10+'))
print(r.groupby(['tier_grp', 'self_class']).agg(n=('raw_exp', 'size'), raw=('raw_exp', 'mean'), share=('share_total', 'mean'), dmg=('damage', 'mean')).round(1).to_string())

print('\n=== residual by battle for class model ===')
g = r.groupby('battle_idx').agg(n=('raw_exp', 'size'), resid=('resid', 'mean'), raw=('raw_exp', 'mean'), share=('share_total', 'mean'), won=('won', 'mean'))
print(g.round(1).to_string())
