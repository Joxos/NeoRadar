import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
for c in ['BB', 'CA', 'DD', 'CV']:
    df['is_' + c] = (df.self_class == c).astype(float)
bt = df.groupby('battle_idx').agg(bt_mean=('self_tier', 'mean')).reset_index()
df = df.merge(bt, on='battle_idx', how='left')
r = df[df.pve == 0].copy().reset_index(drop=True)
CTRL = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']
CLS = ['is_BB', 'is_CA', 'is_DD', 'is_CV']
REL = ['share_high', 'share_same', 'share_low']
for w in ['wpn_main_ap', 'wpn_main_cs', 'wpn_main_he', 'wpn_atba', 'wpn_torpedo', 'wpn_bomb', 'wpn_fire', 'wpn_flood', 'wpn_rocket', 'wpn_laser', 'wpn_missile']:
    r['f_' + w] = np.where(r.damage > 0, r[w] / r.damage, 0)


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo(d, feats):
    y = d.raw_exp.to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        c, *_ = np.linalg.lstsq(design(d[tr], feats), y[tr], rcond=None)
        yh[~tr] = design(d[~tr], feats) @ c
    res = y - yh
    return 1 - np.sum(res**2)/np.sum((y-y.mean())**2), np.mean(np.abs(res))


base = REL + ['bt_mean'] + CTRL + CLS
print('base', lobo(r, base))
fracs = ['f_wpn_main_ap', 'f_wpn_main_he', 'f_wpn_atba', 'f_wpn_torpedo', 'f_wpn_bomb', 'f_wpn_fire', 'f_wpn_flood', 'f_wpn_rocket', 'f_wpn_laser', 'f_wpn_missile']
print('base+weapon fractions', lobo(r, base + fracs))
print('base+torp frac only', lobo(r, base + ['f_wpn_torpedo']))
print('base+torp+he', lobo(r, base + ['f_wpn_torpedo', 'f_wpn_main_he']))
# coefficients
c, *_ = np.linalg.lstsq(design(r, base + fracs), r.raw_exp.to_numpy(float), rcond=None)
print('weapon coefs:')
for f, v in zip(['const'] + base + fracs, c):
    if f.startswith('f_wpn') or f == 'const':
        print(f'  {f:16s} {v:11.2f}')
