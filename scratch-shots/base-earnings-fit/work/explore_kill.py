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
    print(f'{name:54s} p={len(feats):2d} R2={1-np.sum(res**2)/np.sum((y-y.mean())**2):.4f} MAE={np.mean(np.abs(res)):6.1f} RMSE={np.sqrt(np.mean(res**2)):6.1f}')
    return yh


def coefs(feats, d=r):
    c, *_ = np.linalg.lstsq(design(d, feats), d.raw_exp.to_numpy(float), rcond=None)
    return dict(zip(['const'] + feats, c))


print('=== kill bonus tests (random, controls+class) ===')
base = ['share_total'] + CTRL + CLS
yhs = {}
yhs['kill'] = met('share + kills', base[:1] + ['kills'] + base[1:])
yhs['kh10'] = met('share + kill_hp_10 (instead of kills)', base[:1] + ['kill_hp_10'] + base[1:])
yhs['both'] = met('share + kills + kill_hp_10', base[:1] + ['kills', 'kill_hp_10'] + base[1:])
yhs['kh'] = met('share + kill_hp (full HP)', base[:1] + ['kill_hp'] + base[1:])
yhs['split'] = met('share_killed + share_surv + kills', ['share_killed', 'share_surv', 'kills'] + base[1:])
yhs['split_nokill'] = met('share_killed + share_surv (no kills)', ['share_killed', 'share_surv'] + base[1:])
yhs['split_kh10'] = met('share_killed + share_surv + kill_hp_10', ['share_killed', 'share_surv', 'kill_hp_10'] + base[1:])
yhs['split_both'] = met('share_killed + share_surv + kills + kill_hp_10', ['share_killed', 'share_surv', 'kills', 'kill_hp_10'] + base[1:])

print('\ncoefs share+kills:')
for k, v in coefs(['share_total', 'kills'] + CTRL + CLS).items(): print(f'  {k:14s} {v:11.4f}')
print('\ncoefs share+kills+kill_hp_10:')
for k, v in coefs(['share_total', 'kills', 'kill_hp_10'] + CTRL + CLS).items(): print(f'  {k:14s} {v:11.4f}')
print('\ncoefs split+kills:')
for k, v in coefs(['share_killed', 'share_surv', 'kills'] + CTRL + CLS).items(): print(f'  {k:14s} {v:11.4f}')
print('\ncoefs split+kills+kh10:')
for k, v in coefs(['share_killed', 'share_surv', 'kills', 'kill_hp_10'] + CTRL + CLS).items(): print(f'  {k:14s} {v:11.4f}')

print('\n=== bootstrap by battle: share+kills model ===')
feats = ['share_total', 'kills'] + CTRL + CLS
c0 = coefs(feats)
battles = r.battle_idx.unique()
B = 2000
bs = []
for _ in range(B):
    samp = rng.choice(battles, size=len(battles), replace=True)
    parts = [r[r.battle_idx == b] for b in samp]
    d = pd.concat(parts, ignore_index=True)
    cc = coefs(feats, d)
    bs.append([cc['share_total'], cc['kills'], cc['won'], cc['self_tier'], cc['scouting'], cc['planes']])
bs = np.array(bs)
names = ['share_total', 'kills', 'won', 'self_tier', 'scouting', 'planes']
print('coef (median) [2.5%, 97.5%]')
for i, n in enumerate(names):
    print(f'  {n:10s} {c0[n]:10.4f}  [{np.percentile(bs[:,i],2.5):10.4f}, {np.percentile(bs[:,i],97.5):10.4f}]')
print('\n10% hypothesis: b_kill vs 0.1*share')
diff = bs[:,1] - 0.1*bs[:,0]
print('  point diff %.2f, 95%% CI [%.2f, %.2f], share of bootstraps with diff<0: %.3f' % (c0['kills']-0.1*c0['share_total'], np.percentile(diff,2.5), np.percentile(diff,97.5), np.mean(diff<0)))
print('  ratio b/k: point %.3f, 95%% CI [%.3f, %.3f]' % (c0['kills']/c0['share_total'], np.percentile(bs[:,1]/bs[:,0],2.5), np.percentile(bs[:,1]/bs[:,0],97.5)))

print('\n=== bootstrap split model ===')
feats2 = ['share_killed', 'share_surv', 'kills'] + CTRL + CLS
c0b = coefs(feats2)
bs2 = []
for _ in range(B):
    samp = rng.choice(battles, size=len(battles), replace=True)
    d = pd.concat([r[r.battle_idx == b] for b in samp], ignore_index=True)
    cc = coefs(feats2, d)
    bs2.append([cc['share_killed'], cc['share_surv'], cc['kills']])
bs2 = np.array(bs2)
for i, n in enumerate(['share_killed', 'share_surv', 'kills']):
    print(f'  {n:14s} {c0b[n]:10.4f}  [{np.percentile(bs2[:,i],2.5):10.4f}, {np.percentile(bs2[:,i],97.5):10.4f}]')
print('  kill vs 0.1*avg share: point %.2f, CI [%.2f, %.2f], P(<0)=%.3f' % (
    c0b['kills']-0.1*(c0b['share_killed']+c0b['share_surv'])/2,
    np.percentile(bs2[:,2]-0.1*(bs2[:,0]+bs2[:,1])/2,2.5),
    np.percentile(bs2[:,2]-0.1*(bs2[:,0]+bs2[:,1])/2,97.5),
    np.mean(bs2[:,2]-0.1*(bs2[:,0]+bs2[:,1])/2 < 0)))

