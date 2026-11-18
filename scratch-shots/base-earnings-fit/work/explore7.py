import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
df['share_x_self'] = df.share_total * df.self_tier
for c in ['BB', 'CA', 'DD', 'CV', 'SS']:
    df['is_' + c] = (df.self_class == c).astype(float)

# battle tier stats from all human players (random)
bt = df.groupby('battle_idx').agg(bt_mean=('self_tier', 'mean'), bt_max=('self_tier', 'max'), bt_min=('self_tier', 'min')).reset_index()
df = df.merge(bt, on='battle_idx', how='left')
r = df[df.pve == 0].copy().reset_index(drop=True)
BASE = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']


def dums(d, col='battle_idx'):
    return pd.get_dummies(d[col], prefix='b').to_numpy(float)


def design(d, feats, fe=False):
    X = np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])
    if fe:
        X = np.column_stack([X, dums(d)])
    return X


def lobo(d, feats, fe=False):
    y = d.raw_exp.to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        c, *_ = np.linalg.lstsq(design(d[tr], feats), y[tr], rcond=None)
        yh[~tr] = design(d[~tr], feats) @ c
    res = y - yh
    return 1 - np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res))


def fit_fe_r2(d, feats):
    y = d.raw_exp.to_numpy(float)
    X = design(d, feats, True)
    c, *_ = np.linalg.lstsq(X, y, rcond=None)
    res = y - X @ c
    return 1 - np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res))


def coefs(feats, d=r, fe=False, names=None):
    X = design(d, feats, fe); y = d.raw_exp.to_numpy(float)
    c, *_ = np.linalg.lstsq(X, y, rcond=None)
    names = names or (['const'] + feats + ([f'b{i}' for i in range(c.shape[0]-1-len(feats))] if fe else []))
    for f, v in zip(names, c):
        print(f'  {f:22s} {v:11.4f}')
    return c


print('=== within-battle FE: absolute vs relative ===')
F = ['share_total', 'share_tier_w', 'self_tier'] + BASE
print('no FE:', lobo(r, F))
print('FE   :', fit_fe_r2(r, F))
print('coefs with FE:')
coefs(['share_total', 'share_tier_w', 'self_tier'] + BASE, fe=True)

print('\n=== FE + self*share interaction ===')
F = ['share_total', 'share_tier_w', 'share_x_self'] + BASE
print('no FE:', lobo(r, F))
print('FE   :', fit_fe_r2(r, F))
coefs(['share_total', 'share_tier_w', 'share_x_self'] + BASE, fe=True)

print('\n=== FE + diff_w ===')
F = ['share_total', 'share_diff_w'] + BASE
print('no FE:', lobo(r, F))
print('FE   :', fit_fe_r2(r, F))
coefs(['share_total', 'share_diff_w'] + BASE, fe=True)

print('\n=== battle tier instead of self tier ===')
F = ['share_total', 'share_tier_w', 'bt_mean'] + BASE
print('no FE:', lobo(r, F))
coefs(F)

print('\n=== battle residuals vs battle tier/avg ===')
F = ['share_total', 'share_tier_w', 'self_tier'] + BASE
c = coefs(F, show=False) if False else None
X = design(r, F); y = r.raw_exp.to_numpy(float)
c, *_ = np.linalg.lstsq(X, y, rcond=None)
r['resid'] = y - X @ c
g = r.groupby('battle_idx').agg(n=('raw_exp', 'size'), resid=('resid', 'mean'), bt_mean=('bt_mean', 'mean'), bt_max=('bt_max', 'mean'), raw=('raw_exp', 'mean'), share=('share_total', 'mean'), tierw=('share_tier_w', 'mean'))
print(g.round(1).to_string())
print('\ncorr battle resid with bt_mean/bt_max:', g.resid.corr(g.bt_mean), g.resid.corr(g.bt_max))

