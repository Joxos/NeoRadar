import pandas as pd, numpy as np
pd.set_option('display.width', 260)
rng = np.random.default_rng(11)
cd = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\credits_build.csv')
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
bt = df.groupby('battle_idx').agg(bt_mean=('self_tier', 'mean')).reset_index()
cd = cd.merge(bt, on='battle_idx', how='left')
cd['share_pvp'] = cd.share_total * (1 - cd.pve)
cd['share_pve'] = cd.share_total * cd.pve
pvp = cd[cd.pve == 0].copy().reset_index(drop=True)
pve = cd[cd.pve == 1].copy().reset_index(drop=True)


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo(d, feats, target='init_credits'):
    y = d[target].to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        c, *_ = np.linalg.lstsq(design(d[tr], feats), y[tr], rcond=None)
        yh[~tr] = design(d[~tr], feats) @ c
    res = y - yh
    return 1 - np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res)), np.sqrt(np.mean(res**2))


def rep(name, feats, d=pvp):
    r2, mae, rmse = lobo(d, feats)
    print(f'{name:48s} p={len(feats):2d} R2={r2:.4f} MAE={mae:8.0f} RMSE={rmse:8.0f}')


def coefs(feats, d=pvp):
    c, *_ = np.linalg.lstsq(design(d, feats), d.init_credits.to_numpy(float), rcond=None)
    return dict(zip(['const'] + feats, c))


print('=== PvP credits ===')
for f in [['share_total'], ['share_total', 'self_tier'], ['share_total', 'bt_mean'],
          ['share_total', 'self_tier', 'cap'], ['share_total', 'self_tier', 'kills'],
          ['share_total', 'self_tier', 'planes'], ['share_total', 'self_tier', 'alive']]:
    rep(' + '.join(f), f)
print('\ncoefs share+self_tier:')
for k, v in coefs(['share_total', 'self_tier']).items(): print(f'  {k:14s} {v:13.2f}')
print('coefs share+bt_mean:')
for k, v in coefs(['share_total', 'bt_mean']).items(): print(f'  {k:14s} {v:13.2f}')

print('\n=== all 30 ===')
for f in [['share_pvp', 'share_pve'], ['share_pvp', 'share_pve', 'pve'], ['share_pvp', 'share_pve', 'bt_mean']]:
    rep(' + '.join(f), f, cd)
print('coefs share_pvp+share_pve:')
for k, v in coefs(['share_pvp', 'share_pve'], cd).items(): print(f'  {k:14s} {v:13.2f}')

print('\n=== PvE only ===')
for f in [['share_total'], ['share_total', 'kills'], ['share_total', 'alive']]:
    rep(' + '.join(f), f, pve)
for k, v in coefs(['share_total', 'kills'], pve).items(): print(f'  {k:14s} {v:13.2f}')

print('\n=== bootstrap PvP share+self_tier ===')
feats = ['share_total', 'self_tier']
c0 = coefs(feats)
B = 2000
battles = pvp.battle_idx.unique()
bs = []
for _ in range(B):
    samp = rng.choice(battles, size=len(battles), replace=True)
    d = pd.concat([pvp[pvp.battle_idx == b] for b in samp], ignore_index=True)
    cc = coefs(feats, d)
    bs.append([cc['share_total'], cc['self_tier'], cc['const']])
bs = np.array(bs)
for i, n in enumerate(['share_total', 'self_tier', 'const']):
    print(f'  {n:14s} {c0[n]:12.1f} [{np.percentile(bs[:,i],2.5):12.1f}, {np.percentile(bs[:,i],97.5):12.1f}]')
pred = design(pvp, feats) @ np.array([c0['const'], c0['share_total'], c0['self_tier']])
print('  in-sample R2 %.4f MAE %.0f' % (1-np.sum((pvp.init_credits-pred)**2)/np.sum((pvp.init_credits-pvp.init_credits.mean())**2), np.mean(np.abs(pvp.init_credits-pred))))

print('\n=== credits vs raw_exp ===')
for d, name in [(pvp, 'PvP'), (pve, 'PvE'), (cd, 'all')]:
    r2, mae, rmse = lobo(d, ['raw_exp'])
    c = coefs(['raw_exp'], d)
    print(f'  {name:4s} credits = {c["const"]:.0f} + {c["raw_exp"]:.2f}*raw_exp  LOBO R2={r2:.4f} MAE={mae:.0f}')
