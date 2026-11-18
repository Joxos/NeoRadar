import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
df['share_unk'] = df.share_total - df.share_known
df['share_pvp'] = df.share_total * (1 - df.pve)
df['share_pve'] = df.share_total * df.pve
df['diff_pvp'] = df.share_diff_w * (1 - df.pve)
df['tierw_pvp'] = df.share_tier_w * (1 - df.pve)
for c in ['BB', 'CA', 'DD', 'CV', 'SS']:
    df['is_' + c] = (df.self_class == c).astype(float)
bt = df.groupby('battle_idx').agg(bt_mean=('self_tier', 'mean'), bt_max=('self_tier', 'max')).reset_index()
df = df.merge(bt, on='battle_idx', how='left')
df['bt_mean_pvp'] = df.bt_mean * (1 - df.pve)
df['self_pvp'] = df.self_tier * (1 - df.pve)
BASE = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo(d, feats):
    y = d.raw_exp.to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        c, *_ = np.linalg.lstsq(design(d[tr], feats), y[tr], rcond=None)
        yh[~tr] = design(d[~tr], feats) @ c
    res = y - yh
    return 1 - np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res)), np.sqrt(np.mean(res**2))


def rep(name, feats, d=df):
    r2, mae, rmse = lobo(d, feats)
    print(f'{name:64s} p={len(feats):2d} R2={r2:.4f} MAE={mae:6.1f} RMSE={rmse:6.1f}')


def coefs(d, feats):
    c, *_ = np.linalg.lstsq(design(d, feats), d.raw_exp.to_numpy(float), rcond=None)
    for f, v in zip(['const'] + feats, c):
        print(f'  {f:18s} {v:12.4f}')
    return c


R = df[df.pve == 0].copy().reset_index(drop=True)
print('=== random-only candidate refinements ===')
rep('share+diff+self', ['share_total', 'share_diff_w', 'self_tier'] + BASE, R)
rep('share+diff+self+bt_mean', ['share_total', 'share_diff_w', 'self_tier', 'bt_mean'] + BASE, R)
rep('share+diff+bt_mean', ['share_total', 'share_diff_w', 'bt_mean'] + BASE, R)
rep('share+tierw+bt_mean', ['share_total', 'share_tier_w', 'bt_mean'] + BASE, R)
rep('share+tierw+bt_mean+self', ['share_total', 'share_tier_w', 'bt_mean', 'self_tier'] + BASE, R)
rep('share+tierw+self', ['share_total', 'share_tier_w', 'self_tier'] + BASE, R)
print('coefs share+diff+bt_mean:')
coefs(R, ['share_total', 'share_diff_w', 'bt_mean'] + BASE)
print('coefs share+tierw+bt_mean:')
coefs(R, ['share_total', 'share_tier_w', 'bt_mean'] + BASE)

print('\n=== all 629 mode-split models ===')
FLAT = ['share_pvp', 'share_pve', 'pve'] + BASE
rep('share_pvp+share_pve+pve', FLAT)
rep('+ diff_pvp', FLAT + ['diff_pvp'])
rep('+ diff_pvp + self_pvp', FLAT + ['diff_pvp', 'self_pvp'])
rep('+ diff_pvp + self_pvp + bt_mean_pvp', FLAT + ['diff_pvp', 'self_pvp', 'bt_mean_pvp'])
rep('+ class dummies', FLAT + ['diff_pvp', 'self_pvp'] + ['is_BB', 'is_CA', 'is_DD', 'is_CV'])
rep('+ class dummies + share_unk', FLAT + ['diff_pvp', 'self_pvp', 'is_BB', 'is_CA', 'is_DD', 'is_CV', 'share_unk'])
print('coefs all mode-split + diff + self + class:')
coefs(df, FLAT + ['diff_pvp', 'self_pvp', 'is_BB', 'is_CA', 'is_DD', 'is_CV'])
print('\nper-mode LOBO errors of all-model:')
m = lobo(df, FLAT + ['diff_pvp', 'self_pvp', 'is_BB', 'is_CA', 'is_DD', 'is_CV'])
y = df.raw_exp.to_numpy(float)
X = design(df, FLAT + ['diff_pvp', 'self_pvp', 'is_BB', 'is_CA', 'is_DD', 'is_CV'])
c, *_ = np.linalg.lstsq(X, y, rcond=None)
df['yhat_ins'] = X @ c
# recompute LOBO residuals
yh = np.full(len(df), np.nan)
for b in df.battle_idx.unique():
    tr = df.battle_idx != b
    cc, *_ = np.linalg.lstsq(design(df[tr], FLAT + ['diff_pvp', 'self_pvp', 'is_BB', 'is_CA', 'is_DD', 'is_CV']), y[tr], rcond=None)
    yh[~tr] = design(df[~tr], FLAT + ['diff_pvp', 'self_pvp', 'is_BB', 'is_CA', 'is_DD', 'is_CV']) @ cc
df['lobo_resid'] = y - yh
print(df.groupby('pve').agg(n=('raw_exp','size'), mae=('lobo_resid', lambda s: np.mean(np.abs(s))), bias=('lobo_resid','mean'), r2=('raw_exp', lambda s: np.nan)).to_string())
print(df.groupby(['pve','won']).agg(n=('raw_exp','size'), mae=('lobo_resid', lambda s: np.mean(np.abs(s))), bias=('lobo_resid','mean')).round(1).to_string())
print('\nPvE held-out predictions by battle:')
print(df[df.pve==1].groupby('battle_idx').agg(n=('raw_exp','size'), mae=('lobo_resid', lambda s: np.mean(np.abs(s))), bias=('lobo_resid','mean')).round(1).to_string())
