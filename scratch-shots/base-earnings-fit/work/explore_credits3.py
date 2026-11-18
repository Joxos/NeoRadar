import pandas as pd, numpy as np
pd.set_option('display.width', 260)
cd = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\credits_build.csv')
cd['is_BB'] = (cd.self_class == 'BB').astype(float)
cd['is_CV'] = (cd.self_class == 'CV').astype(float)
cd['share_x_pve'] = cd.share_total * cd.pve
cd['share_pvp'] = cd.share_total * (1 - cd.pve)


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo(d, feats, target='init_credits', ridge=0.0):
    y = d[target].to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        Xtr = design(d[tr], feats); Xte = design(d[~tr], feats)
        mu = Xtr[:, 1:].mean(0); sd = Xtr[:, 1:].std(0) + 1e-9
        Z = (Xtr[:, 1:] - mu) / sd; Z = np.column_stack([np.ones(len(Z)), Z])
        A = Z.T @ Z + ridge * np.diag([0] + [1] * (Z.shape[1] - 1))
        c = np.linalg.solve(A, Z.T @ y[tr]) if ridge > 0 else np.linalg.lstsq(Z, y[tr], rcond=None)[0]
        yh[~tr] = np.column_stack([np.ones(len(Xte)), (Xte[:, 1:] - mu) / sd]) @ c
    res = y - yh
    return dict(r2=1 - np.sum(res**2)/np.sum((y-y.mean())**2), mae=np.mean(np.abs(res)), rmse=np.sqrt(np.mean(res**2)))


def rep(name, feats, d=cd, ridge=0.0):
    m = lobo(d, feats, ridge=ridge)
    print(f'{name:52s} p={len(feats):2d} R2={m["r2"]:.4f} MAE={m["mae"]:8.0f} RMSE={m["rmse"]:8.0f}')


def coefs(d, feats):
    c, *_ = np.linalg.lstsq(design(d, feats), d.init_credits.to_numpy(float), rcond=None)
    for f, v in zip(['const'] + feats, c):
        print(f'  {f:16s} {v:14.2f}')
    return c


pvp = cd[cd.pve == 0].copy().reset_index(drop=True)
pve = cd[cd.pve == 1].copy().reset_index(drop=True)
print('=== PvP only 25 rows ===')
rep('damage', ['damage'], pvp)
rep('share', ['share_total'], pvp)
rep('share + kills', ['share_total', 'kills'], pvp)
rep('share + kills + cap', ['share_total', 'kills', 'cap'], pvp)
rep('share + kills + won', ['share_total', 'kills', 'won'], pvp)
rep('share + raw_exp', ['share_total', 'raw_exp'], pvp)
rep('raw_exp', ['raw_exp'], pvp)
rep('raw_exp + won', ['raw_exp', 'won'], pvp)
rep('damage + self_tier', ['damage', 'self_tier'], pvp)
rep('share + self_tier', ['share_total', 'self_tier'], pvp)
rep('share + is_CV', ['share_total', 'is_CV'], pvp)
rep('share + kills + is_CV', ['share_total', 'kills', 'is_CV'], pvp)
rep('share + kills + won + is_CV', ['share_total', 'kills', 'won', 'is_CV'], pvp)
print('\ncoefs share+kills+cap PvP:')
coefs(pvp, ['share_total', 'kills', 'cap'])
print('coefs share+kills+won PvP:')
coefs(pvp, ['share_total', 'kills', 'won'])
print('coefs raw_exp PvP:')
coefs(pvp, ['raw_exp'])
print('coefs damage+self_tier PvP:')
coefs(pvp, ['damage', 'self_tier'])
print('coefs share+self_tier PvP:')
coefs(pvp, ['share_total', 'self_tier'])

print('\n=== PvE only 5 rows ===')
rep('damage', ['damage'], pve)
rep('share', ['share_total'], pve)
rep('share + kills', ['share_total', 'kills'], pve)
rep('raw_exp', ['raw_exp'], pve)
coefs(pve, ['share_total'])
coefs(pve, ['raw_exp'])
print(pve[['battle_idx', 'init_credits', 'raw_exp', 'damage', 'share_total', 'kills']].to_string())

print('\n=== all 30: share_pvp + share_x_pve ===')
rep('share_pvp + share_x_pve', ['share_pvp', 'share_x_pve'])
rep('share_pvp + share_x_pve + kills', ['share_pvp', 'share_x_pve', 'kills'])
rep('share_pvp + share_x_pve + kills + cap', ['share_pvp', 'share_x_pve', 'kills', 'cap'])
rep('share_pvp + share_x_pve + raw_exp*0', ['share_pvp', 'share_x_pve'])
coefs(cd, ['share_pvp', 'share_x_pve'])
coefs(cd, ['share_pvp', 'share_x_pve', 'kills', 'cap'])
