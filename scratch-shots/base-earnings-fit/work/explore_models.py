import pandas as pd, numpy as np
pd.set_option('display.width', 250)
rng = np.random.default_rng(0)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
for c in ['BB', 'CA', 'DD', 'CV']:
    df['is_' + c] = (df.self_class == c).astype(float)


def design(df, feats, add_const=True):
    X = df[feats].to_numpy(dtype=float)
    if add_const:
        X = np.column_stack([np.ones(len(df)), X])
    return X


def ols(X, y):
    coef, *_ = np.linalg.lstsq(X, y, rcond=None)
    return coef


def pred(coef, X):
    return X @ coef


def metrics(y, yhat):
    resid = y - yhat
    ss_res = float(np.sum(resid ** 2))
    ss_tot = float(np.sum((y - y.mean()) ** 2))
    return dict(r2=1 - ss_res / ss_tot, mae=float(np.mean(np.abs(resid))),
                rmse=float(np.sqrt(np.mean(resid ** 2))), bias=float(np.mean(resid)))


def lobo(df, feats, target='raw_exp', add_const=True, model=ols, **kw):
    y = df[target].to_numpy(float)
    yhat = np.full(len(df), np.nan)
    for b in df.battle_idx.unique():
        tr = df.battle_idx != b
        te = ~tr
        Xtr = design(df[tr], feats, add_const)
        Xte = design(df[te], feats, add_const)
        coef = model(Xtr, y[tr], **kw)
        yhat[te] = pred(coef, Xte)
    m = metrics(y, yhat)
    m['yhat'] = yhat
    return m


def report(name, df, feats, target='raw_exp'):
    m = lobo(df, feats, target)
    ins = metrics(df[target], design(df, feats) @ ols(design(df, feats), df[target].to_numpy(float)))
    print(f"{name:38s} p={len(feats):2d}  LOBO R2={m['r2']:.4f} MAE={m['mae']:7.1f} RMSE={m['rmse']:7.1f} | in R2={ins['r2']:.4f}")
    return m


base = ['damage', 'kills', 'cap', 'defence', 'scouting', 'planes', 'potential', 'alive', 'life']
print('=== ALL 629 ===')
report('damage only', df, ['damage'])
report('basic(no won,pve)', df, base)
report('basic+pve', df, base + ['pve'])
report('basic+pve+won', df, base + ['pve', 'won'])
report('basic+pve+selftier+cls', df, base + ['pve', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'])
print()
print('=== RANDOM ONLY 594 ===')
r = df[df.pve == 0].copy()
report('damage only', r, ['damage'])
report('basic(no won)', r, base)
report('basic+won', r, base + ['won'])
report('basic+selftier+selfclass', r, base + ['self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'])
report('basic+selftier', r, base + ['self_tier'])
print()
print('=== target comp (random) ===')
report('dmg by class (replace total)', r, ['dmg_BB', 'dmg_CA', 'dmg_DD', 'dmg_CV', 'dmg_SS'] + base[1:])
report('dmg by class + total', r, base + ['dmg_BB', 'dmg_CA', 'dmg_DD', 'dmg_CV', 'dmg_SS'])
report('share by class + total', r, base + ['share_BB', 'share_CA', 'share_DD', 'share_CV', 'share_SS'])
report('share_total instead of damage', r, ['share_total'] + base[1:])
report('share_total + damage', r, base + ['share_total'])
report('kill_hp_10 instead of kills', r, ['damage', 'kill_hp_10'] + base[2:])
report('kill_hp_10 + kills', r, base + ['kill_hp_10'])
report('kill_hp_10 + share_total', r, ['share_total', 'kill_hp_10'] + base[2:])
report('dmg tier 5-11', r, [f'dmg_t{t}' for t in range(5, 12)] + base[1:])
report('share tier 5-11', r, [f'share_t{t}' for t in range(5, 12)] + base[1:])
report('dmg rel (high/same/low)', r, ['dmg_high', 'dmg_same', 'dmg_low'] + base[1:])
report('share rel (high/same/low)', r, ['share_high', 'share_same', 'share_low'] + base[1:])
report('dmg class + tier', r, [f'dmg_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + [f'dmg_t{t}' for t in range(5, 12)] + base[1:])

print('\ncoefs basic+pve+won (all):')
F = base + ['pve', 'won']
X = design(df, F)
c = ols(X, df.raw_exp.to_numpy(float))
for f, v in zip(['const'] + F, c):
    print(f'{f:12s} {v:12.4f}')

print('\ncoefs class dmg random:')
F = [f'dmg_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + base[1:] + ['won']
c = ols(design(r, F), r.raw_exp.to_numpy(float))
for f, v in zip(['const'] + F, c):
    print(f'{f:12s} {v:12.4f}')

print('\ncoefs basic+share random:')
F = ['share_total'] + base[1:] + ['won']
c = ols(design(r, F), r.raw_exp.to_numpy(float))
for f, v in zip(['const'] + F, c):
    print(f'{f:12s} {v:12.4f}')

print('\ncoefs kill10 random:')
F = ['damage', 'kill_hp_10'] + base[2:] + ['won']
c = ols(design(r, F), r.raw_exp.to_numpy(float))
for f, v in zip(['const'] + F, c):
    print(f'{f:12s} {v:12.4f}')
