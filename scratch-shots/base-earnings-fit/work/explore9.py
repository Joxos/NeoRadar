import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
df['share_unk'] = df.share_total - df.share_known
for c in ['BB', 'CA', 'DD', 'CV']:
    df['is_' + c] = (df.self_class == c).astype(float)
r = df[df.pve == 0].copy().reset_index(drop=True)
CTRL = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won', 'self_tier']
CLS = ['is_BB', 'is_CA', 'is_DD', 'is_CV']


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo_pred(d, feats):
    y = d.raw_exp.to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        c, *_ = np.linalg.lstsq(design(d[tr], feats), y[tr], rcond=None)
        yh[~tr] = design(d[~tr], feats) @ c
    return yh


def met(y, yh):
    res = y - yh
    return 1 - np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res)), np.sqrt(np.mean(res**2))


def rep(name, feats):
    yh = lobo_pred(r, feats)
    r2, mae, rmse = met(r.raw_exp.to_numpy(float), yh)
    print(f'{name:52s} p={len(feats):2d} R2={r2:.4f} MAE={mae:6.1f} RMSE={rmse:6.1f}')
    return yh


MODELS = {}
print('=== model ladder (random 594; all include CTRL + CLS) ===')
MODELS['damage'] = rep('M0 raw damage', ['damage'] + CTRL + CLS)
MODELS['share'] = rep('M1 share_total', ['share_total'] + CTRL + CLS)
MODELS['share_class'] = rep('M2 share by target class', [f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + CTRL + CLS)
MODELS['share_tier'] = rep('M3 share by target tier', [f'share_t{t}' for t in T] + CTRL + CLS)
MODELS['share_rel'] = rep('M4 share by rel tier (hi/same/lo)', ['share_high', 'share_same', 'share_low'] + CTRL + CLS)
MODELS['share_diff'] = rep('M5 share + diff_w', ['share_total', 'share_diff_w'] + CTRL + CLS)
MODELS['share_tierw'] = rep('M5b share + tier_w', ['share_total', 'share_tier_w'] + CTRL + CLS)
MODELS['share_classTier'] = rep('M6 share class + tier_w', [f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + ['share_tier_w'] + CTRL + CLS)
MODELS['share_diff_class'] = rep('M7 share + diff + target class', ['share_total', 'share_diff_w'] + [f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + CTRL + CLS)
MODELS['share_diff_tier'] = rep('M8 share + diff + target tier groups', ['share_total'] + [f'share_t{t}' for t in T] + CTRL + CLS)
print('\n! note share_class and share_tier include share_total implicitly as sum; they replace it.')

print('\n=== paired fold comparison vs M1 share ===')
y = r.raw_exp.to_numpy(float)
for name, yh in MODELS.items():
    if name == 'share':
        continue
    d2 = (y - yh)**2 - (y - MODELS['share'])**2
    # cluster by battle
    by = pd.Series(d2).groupby(r.battle_idx).mean()
    print(f'{name:16s} mean dMSE={d2.mean():9.1f}  folds better={int((by<0).sum())}/25  median fold dMSE={by.median():9.1f}')

print('\n=== coefficients key models ===')


def coefs(feats):
    c, *_ = np.linalg.lstsq(design(r, feats), y, rcond=None)
    for f, v in zip(['const'] + feats, c):
        print(f'  {f:18s} {v:12.4f}')
    return c


print('M1 share:')
coefs(['share_total'] + CTRL + CLS)
print('M2 share_class:')
coefs([f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + CTRL + CLS)
print('M3 share_tier:')
coefs([f'share_t{t}' for t in T] + CTRL + CLS)
print('M5 share_diff:')
coefs(['share_total', 'share_diff_w'] + CTRL + CLS)
