import pandas as pd, numpy as np
pd.set_option('display.width', 260)
cd = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\credits_build.csv')
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
# attach extra self features from dataset (dmg_air, n_ribbons, etc.)
extra = df[df.is_self == 1][['battle_idx', 'dmg_air', 'n_ribbons', 'dmg_high', 'dmg_same', 'dmg_low', 'share_killed', 'share_surv']]
cd = cd.merge(extra, on='battle_idx', how='left')
cd['share_x_pve'] = cd.share_total * cd.pve
cd['is_BB'] = (cd.self_class == 'BB').astype(float)
cd['is_CV'] = (cd.self_class == 'CV').astype(float)
cd['is_CA'] = (cd.self_class == 'CA').astype(float)
cd['share_pvp'] = cd.share_total * (1 - cd.pve)

BASE = ['share_total', 'kills', 'cap', 'defence', 'scouting', 'planes', 'alive']


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo(d, feats, target='init_credits', ridge=0.0):
    y = d[target].to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        Xtr = design(d[tr], feats); Xte = design(d[~tr], feats)
        if ridge > 0:
            mu = Xtr[:, 1:].mean(0); sd = Xtr[:, 1:].std(0) + 1e-9
            Z = (Xtr[:, 1:] - mu) / sd
            Z = np.column_stack([np.ones(len(Z)), Z])
            A = Z.T @ Z + ridge * np.diag([0] + [1] * (Z.shape[1] - 1))
            c = np.linalg.solve(A, Z.T @ y[tr])
            yh[~tr] = np.column_stack([np.ones(len(Xte)), (Xte[:, 1:] - mu) / sd]) @ c
        else:
            c, *_ = np.linalg.lstsq(Xtr, y[tr], rcond=None)
            yh[~tr] = Xte @ c
    res = y - yh
    ss = np.sum(res**2); st = np.sum((y - y.mean())**2)
    return dict(r2=1 - ss/st, mae=np.mean(np.abs(res)), rmse=np.sqrt(np.mean(res**2)))


def rep(name, feats, ridge=0.0):
    m = lobo(cd, feats, ridge=ridge)
    print(f'{name:48s} p={len(feats):2d} R2={m["r2"]:.4f} MAE={m["mae"]:8.0f} RMSE={m["rmse"]:8.0f}')


def coefs(feats):
    X = design(cd, feats); y = cd.init_credits.to_numpy(float)
    c, *_ = np.linalg.lstsq(X, y, rcond=None)
    for f, v in zip(['const'] + feats, c):
        print(f'  {f:16s} {v:14.2f}')


print('=== credits models (30 rows, LOBO) ===')
rep('damage only', ['damage'])
rep('share only', ['share_total'])
rep('share + kills', ['share_total', 'kills'])
rep('share + kills + cap', ['share_total', 'kills', 'cap'])
rep('share + kills + cap + won', ['share_total', 'kills', 'cap', 'won'])
rep('share + kills + cap + won + pve', ['share_total', 'kills', 'cap', 'won', 'pve'])
rep('share + kills + cap + pve + self_tier', ['share_total', 'kills', 'cap', 'pve', 'self_tier'])
rep('share + kills + cap + pve + is_CV', ['share_total', 'kills', 'cap', 'pve', 'is_CV'])
rep('share + kills + cap + pve + is_BB', ['share_total', 'kills', 'cap', 'pve', 'is_BB'])
rep('share + kills + cap + pve + won + is_CV', ['share_total', 'kills', 'cap', 'pve', 'won', 'is_CV'])
rep('share + kills + pve + share_x_pve', ['share_total', 'kills', 'pve', 'share_x_pve'])
rep('share_pvp + share_x_pve + kills + cap', ['share_pvp', 'share_x_pve', 'kills', 'cap'])
rep('raw_exp', ['raw_exp'])
rep('raw_exp + pve', ['raw_exp', 'pve'])
rep('raw_exp + pve + won', ['raw_exp', 'pve', 'won'])
rep('share + kill_hp_10 + pve', ['share_total', 'kill_hp_10', 'pve'])
rep('share + kills + cap + pve (ridge 5)', ['share_total', 'kills', 'cap', 'pve'], ridge=5)
rep('share + kills + cap + pve + won (ridge 5)', ['share_total', 'kills', 'cap', 'pve', 'won'], ridge=5)

print('\ncoefs share+kills+cap+pve+won:')
coefs(['share_total', 'kills', 'cap', 'pve', 'won'])
print('\ncoefs share_pvp+share_x_pve+kills+cap:')
coefs(['share_pvp', 'share_x_pve', 'kills', 'cap'])
print('\ncoefs share+kills+cap+pve+is_CV:')
coefs(['share_total', 'kills', 'cap', 'pve', 'is_CV'])
print('\ncoefs raw_exp+pve:')
coefs(['raw_exp', 'pve'])
print('\ncorr resid of share model with won/pve/tier:')
X = design(cd, ['share_total', 'kills', 'cap', 'pve']); y = cd.init_credits.to_numpy(float)
c, *_ = np.linalg.lstsq(X, y, rcond=None)
cd['resid'] = y - X @ c
print(cd[['resid', 'won', 'pve', 'self_tier', 'raw_exp', 'share_total']].corr().round(3).to_string())
