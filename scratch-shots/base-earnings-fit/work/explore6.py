import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
df['share_unk'] = df.share_total - df.share_known
for c in ['BB', 'CA', 'DD', 'CV', 'SS']:
    df['is_' + c] = (df.self_class == c).astype(float)

# team aggregates
agg = df.groupby(['battle_idx', 'team']).agg(
    team_damage=('damage', 'sum'), team_kills=('kills', 'sum'), team_cap=('cap', 'sum'),
    team_def=('defence', 'sum'), team_spot=('scouting', 'sum'), team_planes=('planes', 'sum'),
    team_n=('account', 'size'), team_raw=('raw_exp', 'sum'), team_share=('share_total', 'sum')).reset_index()
df = df.merge(agg, on=['battle_idx', 'team'], how='left')
enemy = agg.rename(columns={c: 'enemy_' + c for c in agg.columns if c not in ('battle_idx', 'team')})
# enemy team id = 1 - team (but some modes >2 teams); here 2
enemy['team'] = 1 - enemy['team']
df = df.merge(enemy, on=['battle_idx', 'team'], how='left', suffixes=('', '_e'))
df['team_dmg_ratio'] = df.team_damage / df.enemy_team_damage
df['team_kill_ratio'] = df.team_kills / df.enemy_team_kills.replace(0, np.nan)
df['win_margin'] = df.team_damage - df.enemy_team_damage
# relative share of team
df['share_of_team_damage'] = df.damage / df.team_damage.replace(0, np.nan)
df['share_of_team_share'] = df.share_total / df.team_share.replace(0, np.nan)

print('=== PvE team pool test ===')
p = df[df.pve == 1]
for b, g in p.groupby('battle_idx'):
    print('battle', b, 'pool', int(g.raw_exp.sum()), 'raw mean', int(g.raw_exp.mean()), 'dmg mean', int(g.damage.mean()))
    print('  corr raw~damage %.3f  raw~share %.3f  raw~share_of_team_share %.3f  raw~share_of_team_damage %.3f' % (
        g.raw_exp.corr(g.damage), g.raw_exp.corr(g.share_total),
        g.raw_exp.corr(g.share_of_team_share), g.raw_exp.corr(g.share_of_team_damage)))
print('all PvE corr raw~share_of_team_share %.3f  raw~share_total %.3f' % (p.raw_exp.corr(p.share_of_team_share), p.raw_exp.corr(p.share_total)))
print('PvE raw sum per battle', p.groupby('battle_idx').raw_exp.sum().to_dict())

print('\n=== random win coefficient and team stats ===')
r = df[df.pve == 0].copy().reset_index(drop=True)
BASE = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']
BASE2 = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life']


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


def coefs(feats, d=r):
    X = design(d, feats); y = d.raw_exp.to_numpy(float)
    c, *_ = np.linalg.lstsq(X, y, rcond=None)
    for f, v in zip(['const'] + feats, c):
        print(f'  {f:22s} {v:11.4f}')
    return c

F = ['share_total', 'share_tier_w', 'self_tier'] + BASE2
print('no won:', lobo(r, F))
print('with won:', lobo(r, F + ['won']))
print('with team ratios:', lobo(r, F + ['won', 'team_dmg_ratio', 'team_kill_ratio']))
print('with team totals:', lobo(r, F + ['won', 'team_damage', 'enemy_team_damage']))
print('coefs with team ratios:')
coefs(F + ['won', 'team_dmg_ratio', 'team_kill_ratio'])
print('coefs with won only:')
coefs(F + ['won'])

print('\n=== dmg_air / ribbons / class effects ===')
print('corr dmg_air with classes:')
print(r.groupby('self_class')[['dmg_air', 'n_ribbons', 'planes']].mean().round(1).to_string())
F2 = ['share_total', 'share_tier_w', 'self_tier', 'dmg_air', 'n_ribbons'] + BASE
print('dmg_air+ribbons no class:', lobo(r, F2))
print('+class:', lobo(r, F2 + ['is_BB', 'is_CA', 'is_DD', 'is_CV']))
print('coefs dmg_air+ribbons+class:')
coefs(F2 + ['is_BB', 'is_CA', 'is_DD', 'is_CV'])

print('\n=== absolute vs relative tier linear ===')
print('tier_w + self:', lobo(r, ['share_total', 'share_tier_w', 'self_tier'] + BASE))
print('diff_w + self:', lobo(r, ['share_total', 'share_diff_w', 'self_tier'] + BASE))
print('tier_w only:', lobo(r, ['share_total', 'share_tier_w'] + BASE))
print('coefs tier_w+self:')
coefs(['share_total', 'share_tier_w', 'self_tier'] + BASE)
print('coefs diff_w+self:')
coefs(['share_total', 'share_diff_w', 'self_tier'] + BASE)
