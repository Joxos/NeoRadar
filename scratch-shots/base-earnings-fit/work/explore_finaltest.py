import pandas as pd, numpy as np
pd.set_option('display.width', 260)
rng = np.random.default_rng(7)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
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


def met(name, feats, d=r):
    yh = lobo_pred(d, feats)
    y = d.raw_exp.to_numpy(float)
    res = y - yh
    print(f'{name:58s} p={len(feats):2d} R2={1-np.sum(res**2)/np.sum((y-y.mean())**2):.4f} MAE={np.mean(np.abs(res)):6.1f} RMSE={np.sqrt(np.mean(res**2)):6.1f}')
    return yh


def coefs(feats, d=r):
    c, *_ = np.linalg.lstsq(design(d, feats), d.raw_exp.to_numpy(float), rcond=None)
    return dict(zip(['const'] + feats, c))


print('=== relative tier groups vs class ===')
met('share_rel hi/same/lo (final candidate)', ['share_high', 'share_same', 'share_low'] + CTRL + CLS)
met('share_rel + kills? (kills in CTRL already)', ['share_high', 'share_same', 'share_low'] + CTRL + CLS)
met('share_rel + target class shares', ['share_high', 'share_same', 'share_low'] + [f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + CTRL + CLS)
met('share_rel + diff_w', ['share_high', 'share_same', 'share_low', 'share_diff_w'] + CTRL + CLS)
met('share_killed/surv + diff_w', ['share_killed', 'share_surv', 'share_diff_w'] + CTRL + CLS)
met('share_cap_killed/surv + diff_w', ['share_cap_killed', 'share_cap_surv', 'share_diff_w'] + CTRL + CLS)
met('share_total + diff_w (M5)', ['share_total', 'share_diff_w'] + CTRL + CLS)
print('\ncoefs share_rel:')
c = coefs(['share_high', 'share_same', 'share_low'] + CTRL + CLS)
for k, v in c.items(): print(f'  {k:16s} {v:11.4f}')
print('\ncoefs share_killed/surv+diff:')
c = coefs(['share_killed', 'share_surv', 'share_diff_w'] + CTRL + CLS)
for k, v in c.items(): print(f'  {k:16s} {v:11.4f}')

print('\n=== PvE team-pool test ===')
p = df[df.pve == 1].copy()
team = p.groupby('battle_idx').agg(team_raw=('raw_exp', 'sum'), team_share=('share_total', 'sum'), team_damage=('damage', 'sum'), team_kills=('kills','sum')).reset_index()
p = p.merge(team, on='battle_idx', how='left')
p['pool_share'] = p.team_raw * p.share_total / p.team_share
p['pool_damage'] = p.team_raw * p.damage / p.team_damage
for col in ['pool_share', 'pool_damage']:
    res = p.raw_exp - p[col]
    print(f'  {col:12s} R2={1-np.sum(res**2)/np.sum((p.raw_exp-p.raw_exp.mean())**2):.4f} MAE={np.mean(np.abs(res)):6.1f} RMSE={np.sqrt(np.mean(res**2)):6.1f} max={np.max(np.abs(res)):6.1f}')
print('  per battle pool share ratio:', (p.groupby('battle_idx').apply(lambda g: (g.raw_exp/(g.team_raw*g.share_total/g.team_share).replace(0,np.nan)).mean())).round(3).to_dict())
print('\nPvP team-pool counterexample:')
q = r.copy()
tq = q.groupby('battle_idx').agg(team_raw=('raw_exp','sum'), team_share=('share_total','sum'), team_damage=('damage','sum')).reset_index()
q = q.merge(tq, on='battle_idx')
q['pool_share'] = q.team_raw*q.share_total/q.team_share
res = q.raw_exp - q.pool_share
print('  pool_share R2=%.4f MAE=%.1f' % (1-np.sum(res**2)/np.sum((q.raw_exp-q.raw_exp.mean())**2), np.mean(np.abs(res))))

print('\n=== PvE additive model coefficients ===')
met('PvE share+kills+alive', ['share_total', 'kills', 'alive'], d=p)
c = coefs(['share_total', 'kills', 'alive'], d=p)
for k, v in c.items(): print(f'  {k:12s} {v:10.3f}')

