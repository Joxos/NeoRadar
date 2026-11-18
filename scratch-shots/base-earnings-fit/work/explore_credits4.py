import pandas as pd, numpy as np
pd.set_option('display.width', 260)
cd = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\credits_build.csv')
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
extra = df[df.is_self == 1][['battle_idx', 'share_tier_w', 'share_diff_w', 'share_killed', 'share_surv', 'dmg_air', 'n_ribbons']]
cd = cd.merge(extra, on='battle_idx', how='left')
cd['is_BB'] = (cd.self_class == 'BB').astype(float)
cd['is_CV'] = (cd.self_class == 'CV').astype(float)
pvp = cd[cd.pve == 0].copy().reset_index(drop=True)


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo(d, feats, ridge=0.0, target='init_credits'):
    y = d[target].to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        Xtr = design(d[tr], feats); Xte = design(d[~tr], feats)
        mu = Xtr[:, 1:].mean(0); sd = Xtr[:, 1:].std(0) + 1e-9
        Z = (Xtr[:, 1:] - mu) / sd; Z = np.column_stack([np.ones(len(Z)), Z])
        A = Z.T @ Z + ridge * np.diag([0] + [1] * (Z.shape[1] - 1))
        c = np.linalg.solve(A, Z.T @ y[tr]) if ridge else np.linalg.lstsq(Z, y[tr], rcond=None)[0]
        yh[~tr] = np.column_stack([np.ones(len(Xte)), (Xte[:, 1:] - mu) / sd]) @ c
    res = y - yh
    return 1 - np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res)), np.sqrt(np.mean(res**2))


def rep(name, feats, d=pvp, ridge=0.0):
    r2, mae, rmse = lobo(d, feats, ridge)
    print(f'{name:58s} p={len(feats):2d} R2={r2:.4f} MAE={mae:8.0f} RMSE={rmse:8.0f}')


def coefs(d, feats):
    c, *_ = np.linalg.lstsq(design(d, feats), d.init_credits.to_numpy(float), rcond=None)
    for f, v in zip(['const'] + feats, c):
        print(f'  {f:18s} {v:14.2f}')
    return c


print('=== PvP credits (25) ===')
rep('share', ['share_total'])
rep('share + self_tier', ['share_total', 'self_tier'])
rep('share + self_tier + kills', ['share_total', 'self_tier', 'kills'])
rep('share + self_tier + cap', ['share_total', 'self_tier', 'cap'])
rep('share + self_tier + won', ['share_total', 'self_tier', 'won'])
rep('share + self_tier + is_CV', ['share_total', 'self_tier', 'is_CV'])
rep('share + self_tier + is_BB', ['share_total', 'self_tier', 'is_BB'])
rep('share + self_tier + planes', ['share_total', 'self_tier', 'planes'])
rep('share + self_tier + alive', ['share_total', 'self_tier', 'alive'])
rep('damage + self_tier', ['damage', 'self_tier'])
rep('damage + self_tier + kills', ['damage', 'self_tier', 'kills'])
rep('share_tier_w + share + self_tier', ['share_total', 'share_tier_w', 'self_tier'])
rep('share_tier_w + self_tier', ['share_tier_w', 'self_tier'])
rep('share_diff + self_tier', ['share_total', 'share_diff_w', 'self_tier'])
rep('share + self_tier + raw_exp', ['share_total', 'self_tier', 'raw_exp'])
rep('raw_exp + self_tier', ['raw_exp', 'self_tier'])
rep('raw_exp + self_tier + won', ['raw_exp', 'self_tier', 'won'])
rep('raw_exp + self_tier + won + is_CV', ['raw_exp', 'self_tier', 'won', 'is_CV'])
rep('share + self_tier + kills + cap + won', ['share_total', 'self_tier', 'kills', 'cap', 'won'])
print('\ncoefs share+self_tier:')
coefs(pvp, ['share_total', 'self_tier'])
print('coefs share+self_tier+kills+cap+won:')
coefs(pvp, ['share_total', 'self_tier', 'kills', 'cap', 'won'])
print('coefs share_tier_w+self_tier:')
coefs(pvp, ['share_total', 'share_tier_w', 'self_tier'])
print('coefs raw_exp+self_tier:')
coefs(pvp, ['raw_exp', 'self_tier'])
print('coefs raw_exp+self_tier+won+is_CV:')
coefs(pvp, ['raw_exp', 'self_tier', 'won', 'is_CV'])

print('\nresiduals of share+self_tier model:')
c = coefs(pvp, ['share_total', 'self_tier'])
pvp['pred'] = design(pvp, ['share_total', 'self_tier']) @ c
pvp['resid'] = pvp.init_credits - pvp.pred
print(pvp[['battle_idx', 'self_class', 'self_tier', 'won', 'init_credits', 'pred', 'resid', 'share_total', 'damage', 'raw_exp']].round(0).to_string())

print('\n=== all 30 with tier where known ===')
cd['tier_known'] = np.where(cd.pve == 1, 10, cd.self_tier)  # PvE event ship assumed tier 10? sensitivity
rep('share_pvp + share_x_pve + tier_known', ['share_pvp', 'share_x_pve', 'tier_known'], d=cd)
