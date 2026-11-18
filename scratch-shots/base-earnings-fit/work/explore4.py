import pandas as pd, numpy as np
pd.set_option('display.width', 260)
df = pd.read_csv(r'D:\source\dsh\NeoApeRadar\scratch-shots\base-earnings-fit\work\dataset_build.csv')
for c in ['BB', 'CA', 'DD', 'CV']:
    df['is_' + c] = (df.self_class == c).astype(float)
T = list(range(5, 12))
df['share_known'] = df[[f'share_t{t}' for t in T]].sum(axis=1)
df['share_unk'] = df.share_total - df.share_known
df['share_tier_w'] = sum(t * df[f'share_t{t}'] for t in T)
df['share_tier2_w'] = sum(t * t * df[f'share_t{t}'] for t in T)
df['share_diff_w'] = df.share_tier_w - df.self_tier * df.share_known
df['dmg_tier_w'] = sum(t * df[f'dmg_t{t}'] for t in T)
r = df[df.pve == 0].copy()
BASE = ['kills', 'cap', 'defence', 'scouting', 'planes', 'alive', 'life', 'won']


def design(d, feats):
    return np.column_stack([np.ones(len(d))] + [d[f].to_numpy(float) for f in feats])


def lobo(d, feats, seed=0):
    y = d.raw_exp.to_numpy(float); yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = d.battle_idx != b
        Xtr = design(d[tr], feats); Xte = design(d[~tr], feats)
        c, *_ = np.linalg.lstsq(Xtr, y[tr], rcond=None)
        yh[~tr] = Xte @ c
    res = y - yh
    return dict(r2=1 - np.sum(res**2)/np.sum((y-y.mean())**2), mae=np.mean(np.abs(res)), rmse=np.sqrt(np.mean(res**2)))


def rep(name, feats, d=r):
    m = lobo(d, feats)
    print(f'{name:56s} p={len(feats):2d} R2={m["r2"]:.4f} MAE={m["mae"]:6.1f} RMSE={m["rmse"]:6.1f}')


def coefs(feats, d=r, show=True):
    X = design(d, feats); y = d.raw_exp.to_numpy(float)
    c, *_ = np.linalg.lstsq(X, y, rcond=None)
    if show:
        print('  const %.2f' % c[0])
        for f, v in zip(feats, c[1:]):
            print(f'  {f:16s} {v:12.5f}')
    return c

print('=== moments models (random 594) ===')
rep('share_total', ['share_total'] + BASE)
rep('share_total + share_tier_w', ['share_total', 'share_tier_w'] + BASE)
rep('share_total + share_tier_w + share_tier2_w', ['share_total', 'share_tier_w', 'share_tier2_w'] + BASE)
rep('share_total*(1+self_tier)', ['share_total', 'share_total'] + BASE)  # placeholder
r['share_x_selftier'] = r.share_total * r.self_tier
r['share_x_tierw'] = r.share_total * r.share_tier_w
rep('share_total + self_tier*share', ['share_total', 'share_x_selftier'] + BASE)
rep('share_total + share_diff_w', ['share_total', 'share_diff_w'] + BASE)
rep('share_total + share_diff_w + self_tier', ['share_total', 'share_diff_w', 'self_tier'] + BASE)
rep('share_total + share_diff_w + self_tier + class', ['share_total', 'share_diff_w', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE)
rep('share_known + share_unk + tierw + self', ['share_known', 'share_unk', 'share_diff_w', 'self_tier'] + BASE)
rep('share_diff groups + self + class', [f'share_d{i}' for i in (-2, -1, 0, 1, 2)] + ['share_unk', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE)
rep('share_tier groups + self + class', [f'share_t{t}' for t in T] + ['share_unk', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE)
print()
print('=== coefficients key models ===')
print('share_total + share_tier_w + share_diff_w?')
coefs(['share_total', 'share_tier_w', 'share_diff_w'] + BASE)
print('\nshare_diff_w + self_tier + class:')
coefs(['share_total', 'share_diff_w', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE)
print('\nshare_diff groups + self + class:')
coefs([f'share_d{i}' for i in (-2, -1, 0, 1, 2)] + ['share_unk', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE)
print('\nshare_tier groups + self + class:')
coefs([f'share_t{t}' for t in T] + ['share_unk', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE)
print('\nshare class + self class + tierw:')
coefs([f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + ['share_unk', 'share_diff_w', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE)
rep('share class + self class + tierw', [f'share_{c}' for c in ['BB', 'CA', 'DD', 'CV', 'SS']] + ['share_unk', 'share_diff_w', 'self_tier', 'is_BB', 'is_CA', 'is_DD', 'is_CV'] + BASE)

print('\n=== self class counts random ===')
print(r.self_class.value_counts().to_string())
print(r.groupby('self_class')[['raw_exp', 'damage', 'share_total', 'kills', 'cap', 'scouting', 'planes']].mean().round(1).to_string())
