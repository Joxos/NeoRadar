import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
for c in ['BB', 'CA', 'DD', 'CV']:
    df['is_' + c] = (df.self_class == c).astype(float)
bt = df.groupby('battle_idx').agg(bt_mean=('self_tier', 'mean'), bt_max=('self_tier', 'max')).reset_index()
df = df.merge(bt, on='battle_idx', how='left')
df['bt_mean_pvp'] = df.bt_mean * (1 - df.pve)
df['self_pvp'] = df.self_tier * (1 - df.pve)
r = df[df.pve == 0].copy().reset_index(drop=True)
CTRL = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']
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
    print(f'{name:56s} p={len(feats):2d} R2={1-np.sum(res**2)/np.sum((y-y.mean())**2):.4f} MAE={np.mean(np.abs(res)):6.1f} RMSE={np.sqrt(np.mean(res**2)):6.1f}')
    return yh


def coefs(feats, d=r):
    c, *_ = np.linalg.lstsq(design(d, feats), d.raw_exp.to_numpy(float), rcond=None)
    return dict(zip(['const'] + feats, c))


REL = ['share_high', 'share_same', 'share_low']
print('=== PvP final candidates ===')
met('REL + self_tier + CLS', REL + ['self_tier'] + CTRL + CLS)
met('REL + bt_mean + CLS', REL + ['bt_mean'] + CTRL + CLS)
met('REL + bt_mean + self_tier + CLS', REL + ['bt_mean', 'self_tier'] + CTRL + CLS)
met('REL + CLS (no tier)', REL + CTRL + CLS)
met('REL + self_tier (no CLS)', REL + ['self_tier'] + CTRL)
met('share_total + diff + self + CLS', ['share_total', 'share_diff_w', 'self_tier'] + CTRL + CLS)
met('REL + target class + self + CLS', REL + [f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + ['self_tier'] + CTRL + CLS)
print('\ncoefs REL+self+CLS:')
c = coefs(REL + ['self_tier'] + CTRL + CLS)
for k, v in c.items(): print(f'  {k:16s} {v:11.4f}')
print('\ncoefs REL+bt_mean+CLS:')
c2 = coefs(REL + ['bt_mean'] + CTRL + CLS)
for k, v in c2.items(): print(f'  {k:16s} {v:11.4f}')
print('\ncoefs REL+self+no CLS:')
for k, v in coefs(REL + ['self_tier'] + CTRL).items(): print(f'  {k:16s} {v:11.4f}')

print('\n=== all 629 with PvE split ===')
RELp = ['share_high', 'share_same', 'share_low', 'share_unk']
allf = ['share_high', 'share_same', 'share_low', 'share_pve', 'pve'] + CTRL + ['self_pvp'] + CLS
met('RELp PvP + share_pve + pve + self + CLS', allf, d=df)
c3 = coefs(allf, d=df)
for k, v in c3.items(): print(f'  {k:16s} {v:11.4f}')
df['lobo_res'] = df.raw_exp - lobo_pred(df, allf)
print('\nper-mode LOBO:')
print(df.groupby('pve').agg(n=('raw_exp','size'), mae=('lobo_res', lambda s: np.mean(np.abs(s))), bias=('lobo_res','mean')).round(1).to_string())
print(df[df.pve==1].groupby('battle_idx').agg(n=('raw_exp','size'), mae=('lobo_res', lambda s: np.mean(np.abs(s))), bias=('lobo_res','mean')).round(1).to_string())
