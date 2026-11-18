import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
wp = [c for c in df.columns if c.startswith('dmg_') and c not in ('dmg_air',)]
# restrict to weapon groups
wp = ['dmg_main_ap', 'dmg_main_cs', 'dmg_main_he', 'dmg_atba', 'dmg_torpedo', 'dmg_bomb', 'dmg_fire', 'dmg_ram', 'dmg_flood', 'dmg_dbomb', 'dmg_sea_mine', 'dmg_rocket', 'dmg_skip', 'dmg_laser', 'dmg_event', 'dmg_adbomb', 'dmg_missile']
print('weapon sum vs damage max diff', (df[wp].sum(axis=1) - df.damage).abs().max())
print('weapon totals:', df[wp].sum().round(0).to_dict())
print('shields describe:', df.damage_shields.describe().round(0).to_dict())
print('shields >0 by pve', df.groupby('pve').damage_shields.apply(lambda s: (s > 0).sum()).to_dict())
print('shields sum by pve', df.groupby('pve').damage_shields.sum().to_dict())
print('corr shields raw_exp', df.damage_shields.corr(df.raw_exp))
print(df[df.damage_shields > 0][['battle_idx','pve','raw_exp','damage','damage_shields','dmg_laser','dmg_phaser' if 'dmg_phaser' in df else 'dmg_laser']].head().to_string())

# fit basic models with shields
r = df[df.pve == 0].copy()
p = df[df.pve == 1].copy()
for c in ['BB', 'CA', 'DD', 'CV']:
    df['is_' + c] = (df.self_class == c).astype(float)
    r['is_' + c] = (r.self_class == c).astype(float)
    p['is_' + c] = (p.self_class == c).astype(float)
T = list(range(5, 12))
for d in (df, r, p):
    d['share_known'] = d[[f'share_t{t}' for t in T]].sum(axis=1)
    d['share_tier_w'] = sum(t * d[f'share_t{t}'] for t in T)
    d['share_diff_w'] = d.share_tier_w - d.self_tier * d.share_known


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


CTRL = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']
CLS = ['is_BB', 'is_CA', 'is_DD', 'is_CV']
base = ['share_high', 'share_same', 'share_low', 'share_diff_w'] + CTRL + CLS
print('\n=== shields effect ===')
for feats, name in [(base, 'base rel'), (base + ['share_diff_w'], 'base+diff'), (base + ['damage_shields'], 'base+shields'), (base + ['damage_shields', 'share_diff_w'], 'base+shields+diff')]:
    print(name, lobo(r, feats))
print('\nPvE:')
for feats, name in [(['share_total'], 'share'), (['share_total', 'damage_shields'], 'share+shields'), (['share_total', 'kills', 'alive'], 'share+kills+alive'), (['share_total', 'damage_shields', 'kills', 'alive'], 'share+shields+kills+alive')]:
    print(name, lobo(p, feats))
print('\nall:')
for feats, name in [(['share_high', 'share_same', 'share_low', 'share_diff_w', 'pve'] + CTRL + CLS, 'base'), (['share_high', 'share_same', 'share_low', 'share_diff_w', 'pve', 'damage_shields'] + CTRL + CLS, 'base+shields')]:
    print(name, lobo(df, feats))
