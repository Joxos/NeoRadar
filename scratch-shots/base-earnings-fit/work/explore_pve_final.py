import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
wp = ['dmg_main_ap', 'dmg_main_cs', 'dmg_main_he', 'dmg_atba', 'dmg_torpedo', 'dmg_bomb', 'dmg_fire', 'dmg_ram', 'dmg_flood', 'dmg_dbomb', 'dmg_sea_mine', 'dmg_rocket', 'dmg_skip', 'dmg_other', 'dmg_laser', 'dmg_event', 'dmg_adbomb', 'dmg_missile']
print('weapon sum vs damage max diff', (df[wp].sum(axis=1) - df.damage).abs().max())
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
for c in ['BB', 'CA', 'DD', 'CV']:
    df['is_' + c] = (df.self_class == c).astype(float)
bt = df.groupby('battle_idx').agg(bt_mean=('self_tier', 'mean'), bt_max=('self_tier', 'max')).reset_index()
df = df.merge(bt, on='battle_idx', how='left')
r = df[df.pve == 0].copy().reset_index(drop=True)
p = df[df.pve == 1].copy().reset_index(drop=True)


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo(d, feats):
    y = d.raw_exp.to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        c, *_ = np.linalg.lstsq(design(d[tr], feats), y[tr], rcond=None)
        yh[~tr] = design(d[~tr], feats) @ c
    res = y - yh
    return yh, 1 - np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res)), np.sqrt(np.mean(res**2))


def coefs(d, feats):
    c, *_ = np.linalg.lstsq(design(d, feats), d.raw_exp.to_numpy(float), rcond=None)
    return dict(zip(['const'] + feats, c))


CTRL = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']
CLS = ['is_BB', 'is_CA', 'is_DD', 'is_CV']
REL = ['share_high', 'share_same', 'share_low']
FP = REL + ['bt_mean'] + CTRL + CLS
yh, r2, mae, rmse = lobo(r, FP)
print('PvP final R2 %.4f MAE %.1f RMSE %.1f' % (r2, mae, rmse))
c = coefs(r, FP)
for k, v in c.items(): print(f'  {k:16s} {v:12.4f}')

print('\n=== PvE simple ===')
for feats in [['share_total'], ['share_total', 'kills'], ['share_total', 'alive'], ['share_total', 'life'], ['share_total', 'scouting']]:
    yh, r2, mae, rmse = lobo(p, feats)
    print(feats, 'R2 %.4f MAE %.1f RMSE %.1f' % (r2, mae, rmse))
yh, r2, mae, rmse = lobo(p, ['share_total'])
c = coefs(p, ['share_total'])
print('coefs', c)
p['pred'] = yh; p['res'] = p.raw_exp - p.pred
print(p.groupby('battle_idx').agg(n=('raw_exp','size'), raw=('raw_exp','mean'), pred=('pred','mean'), resid=('res','mean'), mae=('res', lambda s: np.mean(np.abs(s)))).round(1).to_string())

print('\n=== combined mode-specific LOBO ===')
# combine predictions from separate models
yh_pvp = lobo(r, FP)[0]
yh_pve = lobo(p, ['share_total'])[0]
y = df.raw_exp.to_numpy(float)
yh = np.concatenate([yh_pvp, yh_pve])
res = y - yh
print('overall R2 %.4f MAE %.1f RMSE %.1f' % (1-np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res)), np.sqrt(np.mean(res**2))))
print('per mode: PvP R2 %.4f MAE %.1f | PvE R2 %.4f MAE %.1f' % (*(lobo(r, FP)[1:3]), *(lobo(p, ['share_total'])[1:3])))
