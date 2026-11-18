import pandas as pd, numpy as np
pd.set_option('display.width', 260)
rng = np.random.default_rng(20261117)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
for c in ['BB', 'CA', 'DD', 'CV']:
    df['is_' + c] = (df.self_class == c).astype(float)
r = df[df.pve == 0].copy().reset_index(drop=True)
CTRL = ['cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won', 'self_tier']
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


def met(name, feats):
    yh = lobo_pred(r, feats)
    y = r.raw_exp.to_numpy(float)
    res = y - yh
    print(f'{name:58s} p={len(feats):2d} R2={1-np.sum(res**2)/np.sum((y-y.mean())**2):.4f} MAE={np.mean(np.abs(res)):6.1f} RMSE={np.sqrt(np.mean(res**2)):6.1f}')


def coefs(feats, d=r):
    c, *_ = np.linalg.lstsq(design(d, feats), d.raw_exp.to_numpy(float), rcond=None)
    return dict(zip(['const'] + feats, c))


print('=== capped vs uncapped ===')
met('share_total (uncapped)', ['share_total'] + CTRL + CLS)
met('share_cap', ['share_cap'] + CTRL + CLS)
met('share_cap + kills', ['share_cap', 'kills'] + CTRL + CLS)
met('share_cap_killed + share_cap_surv + kills', ['share_cap_killed', 'share_cap_surv', 'kills'] + CTRL + CLS)
met('share_cap_killed + share_cap_surv', ['share_cap_killed', 'share_cap_surv'] + CTRL + CLS)
met('share_cap_killed + share_cap_surv + kills + kh10', ['share_cap_killed', 'share_cap_surv', 'kills', 'kill_hp_10'] + CTRL + CLS)
met('share_killed + share_surv + kills (uncapped)', ['share_killed', 'share_surv', 'kills'] + CTRL + CLS)

print('\ncoefs capped split + kills:')
c = coefs(['share_cap_killed', 'share_cap_surv', 'kills'] + CTRL + CLS)
for k, v in c.items():
    print(f'  {k:18s} {v:11.4f}')
print('  net kill premium = b + a_killed - a_surv = %.2f' % (c['kills'] + c['share_cap_killed'] - c['share_cap_surv']))
print('  10%% of a_surv = %.2f' % (0.1 * c['share_cap_surv']))

print('\n=== bootstrap capped split model ===')
feats = ['share_cap_killed', 'share_cap_surv', 'kills'] + CTRL + CLS
battles = r.battle_idx.unique()
bs = []
for _ in range(2000):
    samp = rng.choice(battles, size=len(battles), replace=True)
    d = pd.concat([r[r.battle_idx == b] for b in samp], ignore_index=True)
    cc = coefs(feats, d)
    bs.append([cc['share_cap_killed'], cc['share_cap_surv'], cc['kills'], cc['won'], cc['self_tier']])
bs = np.array(bs)
names = ['share_cap_killed', 'share_cap_surv', 'kills', 'won', 'self_tier']
for i, n in enumerate(names):
    print(f'  {n:18s} {c[n]:10.3f}  [{np.percentile(bs[:,i],2.5):10.3f}, {np.percentile(bs[:,i],97.5):10.3f}]')
net = bs[:,2] + bs[:,0] - bs[:,1]
print('  net kill premium %.2f [%.2f, %.2f]' % (c['kills'] + c['share_cap_killed'] - c['share_cap_surv'], np.percentile(net,2.5), np.percentile(net,97.5)))
print('  vs 0.1*a_surv: diff %.2f [%.2f, %.2f], P(premium<10%%)=%.3f' % (
    c['kills'] + c['share_cap_killed'] - c['share_cap_surv'] - 0.1*c['share_cap_surv'],
    np.percentile(net - 0.1*bs[:,1], 2.5), np.percentile(net - 0.1*bs[:,1], 97.5),
    np.mean(net < 0.1*bs[:,1])))
print('  a_killed - a_surv: %.2f [%.2f, %.2f]' % (c['share_cap_killed']-c['share_cap_surv'], np.percentile(bs[:,0]-bs[:,1],2.5), np.percentile(bs[:,0]-bs[:,1],97.5)))
print('  b_kill - 0.1*a_surv: %.2f [%.2f, %.2f]' % (c['kills']-0.1*c['share_cap_surv'], np.percentile(bs[:,2]-0.1*bs[:,1],2.5), np.percentile(bs[:,2]-0.1*bs[:,1],97.5)))

print('\n=== overkill stats ===')
print('target share>1:', (r.share_killed - r.share_cap_killed).mean(), 'mean overkill share per player', (r.share_killed-r.share_cap_killed).mean())
print('share total vs cap diff describe:', (r.share_total - r.share_cap).describe().round(3).to_dict())
print('corr share vs cap', r.share_total.corr(r.share_cap))
