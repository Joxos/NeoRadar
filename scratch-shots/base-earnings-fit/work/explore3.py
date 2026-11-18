import pandas as pd, numpy as np
pd.set_option('display.width', 250)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
for c in ['BB', 'CA', 'DD', 'CV']:
    df['is_' + c] = (df.self_class == c).astype(float)
r = df[df.pve == 0].copy()
BASE = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo(d, feats):
    y = d.raw_exp.to_numpy(float)
    yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        Xtr = design(d[tr], feats); Xte = design(d[~tr], feats)
        c, *_ = np.linalg.lstsq(Xtr, y[tr], rcond=None)
        yh[~tr] = Xte @ c
    res = y - yh
    ss = np.sum(res ** 2); st = np.sum((y - y.mean()) ** 2)
    return 1 - ss / st, np.mean(np.abs(res)), np.sqrt(np.mean(res ** 2))


def rep(name, feats, d=r):
    r2, mae, rmse = lobo(d, feats)
    print(f'{name:52s} p={len(feats):2d} R2={r2:.4f} MAE={mae:6.1f} RMSE={rmse:6.1f}')


def coefs(feats, d=r):
    X = design(d, feats); y = d.raw_exp.to_numpy(float)
    c, *_ = np.linalg.lstsq(X, y, rcond=None)
    print('  const %.2f' % c[0])
    for f, v in zip(feats, c[1:]):
        print(f'  {f:14s} {v:10.4f}')
    return c


print('=== tier function forms (random only) ===')
rep('share_total', ['share_total'] + BASE)
rep('share_rel high/same/low', ['share_high', 'share_same', 'share_low'] + BASE)
rep('share_diff -2..+2', [f'share_d{i}' for i in (-2, -1, 0, 1, 2)] + BASE)
rep('share_tier 5..11', [f'share_t{i}' for i in range(5, 12)] + BASE)
rep('share_diff + self_tier', [f'share_d{i}' for i in (-2, -1, 0, 1, 2)] + BASE + ['self_tier'])
rep('share_tier + self_tier', [f'share_t{i}' for i in range(5, 12)] + BASE + ['self_tier'])
rep('share_tier + selfclass dummies', [f'share_t{i}' for i in range(5, 12)] + BASE + ['is_BB', 'is_CA', 'is_DD', 'is_CV'])
print()
print('=== share by class + tier-ish ===')
rep('share_class', [f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + BASE)
rep('share_class*? shareclass + share_diff', [f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + [f'share_d{i}' for i in (-2, -1, 0, 1, 2)] + BASE)
print()
print('class share coefficients:')
coefs([f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + BASE)
print('\ntier share coefficients:')
coefs([f'share_t{i}' for i in range(5, 12)] + BASE)
print('\ndiff share coefficients:')
coefs([f'share_d{i}' for i in (-2, -1, 0, 1, 2)] + BASE)
print('\ndiff share + self tier + class:')
coefs([f'share_d{i}' for i in (-2, -1, 0, 1, 2)] + ['self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE)

print('\n=== mean share by target diff, by self tier ===')
long = []
# rebuild from raw? use aggregate: mean share_d weighted by damage not exact; just show totals
for st, g in r.groupby('self_tier'):
    print('self_tier', st, 'n', len(g), 'raw mean', round(g.raw_exp.mean(), 1))
    print('  share by diff:', {f'd{i}': round(g[f'share_d{i}'].sum(), 1) for i in (-2, -1, 0, 1, 2)})
    print('  dmg  by diff:', {f'd{i}': int(g[f'dmg_d{i}'].sum()) for i in (-2, -1, 0, 1, 2)})

print('\n=== killed vs surviving share ===')
rep('share_total + kills', ['share_total'] + BASE)
rep('share_killed + share_surv', ['share_killed', 'share_surv'] + BASE)
rep('share_killed + share_surv + kills', ['share_killed', 'share_surv', 'kills'] + BASE)
print('coefs share_killed/surv:')
coefs(['share_killed', 'share_surv', 'kills'] + BASE)

print('\n=== per-target count sanity ===')
print('random: share_total vs share_class sum max diff', (r.share_total - (r.share_BB + r.share_CA + r.share_DD + r.share_CV + r.share_SS)).abs().max())
print('random: share_total vs share_low+same+high', (r.share_total - (r.share_low + r.share_same + r.share_high)).abs().max())
print('random: share_total vs share_diff sum', (r.share_total - sum(r[f'share_d{i}'] for i in (-2, -1, 0, 1, 2))).abs().max())
print('random: share_total vs share_killed+surv', (r.share_total - (r.share_killed + r.share_surv)).abs().max())
print('random share_total > 1 count', (r.share_total > 1).sum(), 'max', r.share_total.max())
