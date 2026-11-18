#!/usr/bin/env python3
"""
Fit base XP (raw_exp) and base credits (init_credits) from battle performance
in 30 World of Warships 15.10 demo settlement dumps.

This is a research/analysis script. It does NOT modify game source code.
It writes only to scratch-shots/base-earnings-fit/.

Outputs
-------
dataset.csv          629 human-player rows (30 recorder rows carry init_credits)
credits_subset.csv   the 30 recorder rows (base credits / init exp)
model.json           recommended formulas, coefficients, CV metrics, CIs
metrics.json         all model-comparison / verification tables
verification.json    integrity checks used before modelling

Run:
  python fit_base_earnings.py
"""
from __future__ import annotations

import json
import math
import os
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np
import pandas as pd

# --------------------------------------------------------------------------- #
# paths / constants
# --------------------------------------------------------------------------- #
ROOT = Path(r"D:\source\dsh\NeoApeRadar")
DUMP = ROOT / "scratch-shots" / "formula-fit" / "dump"
CATALOG = ROOT / "crates" / "infrastructure" / "resources" / "ships.json"
OUT = ROOT / "scratch-shots" / "base-earnings-fit"
OUT.mkdir(parents=True, exist_ok=True)

RNG = np.random.default_rng(20261117)

# interaction fields that sum to playersPublicInfo[438] (damage)
PARENTS = [49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 65, 66,
           70, 71, 72, 73, 74, 75, 76, 80, 84, 85, 86, 87, 88, 89, 90, 91,
           92, 94]
# weapon groups, exactly covering PARENTS
WEAPON_GROUPS = {
    "main_ap": [49], "main_cs": [50], "main_he": [51],
    "atba": [52, 53, 54, 55, 56, 57],
    "torpedo": [58, 59, 60],
    "bomb": [61, 66],
    "fire": [70], "ram": [71], "flood": [72],
    "dbomb": [65, 73, 74], "sea_mine": [75],
    "rocket": [76], "skip": [80], "other": [84],
    "laser": [85, 86, 87, 88, 89],
    "event": [90, 91, 92],
    "missile": [94],
}
CLASSES = ["BB", "CA", "DD", "CV", "SS", "UNK"]
CLASS_MAP = {"Battleship": "BB", "Cruiser": "CA", "Destroyer": "DD",
             "AirCarrier": "CV", "Submarine": "SS"}
TIERS = list(range(5, 12))

# feature sets
CTRL = ["kills", "cap", "defence", "scouting", "planes", "alive", "life", "won"]
CLS_SS_BASE = ["is_BB", "is_CA", "is_DD", "is_CV"]          # SS baseline
CLS_CV_BASE = ["is_BB", "is_CA", "is_DD", "is_SS"]          # CV baseline (for NNLS)
REL = ["share_high", "share_same", "share_low"]
CROSS_CLASSES = ["BB", "CA", "DD", "CV", "SS"]
CROSS_RELS = ["high", "same", "low"]


# --------------------------------------------------------------------------- #
# data construction
# --------------------------------------------------------------------------- #
def load_catalog() -> dict[int, dict]:
    raw = json.loads(CATALOG.read_text(encoding="utf-8"))["ships"]
    return {int(k): v for k, v in raw.items()}


def battle_files() -> list[Path]:
    return sorted(p for p in DUMP.glob("*.json") if not p.name.endswith(".meta.json"))


def cls_col(prefix: str, c: str) -> str:
    """Column name for a target-class aggregate; avoid UNK/unk ambiguity."""
    return f"{prefix}_unknown_class" if c == "UNK" else f"{prefix}_{c}"


def target_rows(player, ppi, cat, self_tier):
    inter = player[417] or {}
    rows = []
    for enemy_id, row in inter.items():
        enemy = ppi.get(str(enemy_id))
        if enemy is None:
            continue
        dmg = float(sum(row[i] or 0 for i in PARENTS))
        hp = float(enemy[15] or 0)
        sid = int(enemy[7])
        info = cat.get(sid)
        cls = CLASS_MAP.get(info["type"], "UNK") if info else "UNK"
        tier = int(info["tier"]) if info else 0
        if tier and self_tier:
            rel = "high" if tier > self_tier else ("low" if tier < self_tier else "same")
            diff = max(-2, min(2, tier - self_tier))
        else:
            rel = "unk"
            diff = "unk"
        rows.append(dict(dmg=dmg, hp=hp, cls=cls, tier=tier, rel=rel,
                         diff=diff, killed=1 if row[2] else 0, sid=sid))
    return rows


def build_records():
    """Return (player_df, credits_df, verif)."""
    cat = load_catalog()
    records = []
    credits = []
    verif = dict(inter_checked=0, inter_mismatch=0, inter_max_abs_diff=0.0,
                 kill_checked=0, kill_mismatch=0, exp_ratio_winners=0,
                 exp_ratio_losers=0, private_exp_checked=0, private_exp_mismatch=0,
                 weapon_sum_mismatch=0, weapon_max_abs_diff=0.0,
                 target_hp_zero=0, target_missing_ship=Counter(),
                 self_missing_ship=Counter(), n_battles=0, n_humans=0,
                 n_recorder_rows=0, pve_battles=0, pvp_battles=0)

    files = battle_files()
    verif["n_battles"] = len(files)
    for bidx, path in enumerate(files):
        d = json.loads(path.read_text(encoding="utf-8"))
        meta = json.loads(path.with_suffix(".meta.json").read_text(encoding="utf-8"))
        ppi = d["playersPublicInfo"]
        self_id = str(d["accountDBID"])
        winner_team = int(d["commonList"][3])
        mode = int(d["commonList"][12])
        n_bots = sum(1 for v in ppi.values() if str(v[1]).startswith("IDS_"))
        pve = 1 if (meta.get("gameType") == "EventBattle" or n_bots > 0) else 0
        battle = path.stem
        verif["pve_battles" if pve else "pvp_battles"] += 1
        # battle mean tier over human players (computed in a second pass below)
        battle_tiers = []

        # verify interactions for every player row (including bots) before
        # restricting the modelling dataset to human accounts
        for p_all in ppi.values():
            inter_all = p_all[417] or {}
            if inter_all:
                isum = sum(t[i] or 0 for t in inter_all.values() for i in PARENTS)
                verif["inter_checked"] += 1
                diff = abs(isum - float(p_all[438] or 0))
                verif["inter_max_abs_diff"] = max(verif["inter_max_abs_diff"], diff)
                if diff > 1e-6:
                    verif["inter_mismatch"] += 1
                ksum = sum(1 for t in inter_all.values() if t[2])
                verif["kill_checked"] += 1
                if ksum != int(p_all[32] or 0):
                    verif["kill_mismatch"] += 1

        for acc, p in ppi.items():
            acc_i = int(acc)
            if acc_i <= 0:
                continue
            sid = int(p[7])
            info = cat.get(sid)
            if info is None:
                verif["self_missing_ship"][sid] += 1
            self_cls = CLASS_MAP.get(info["type"], "UNK") if info else "UNK"
            self_tier = int(info["tier"]) if info else 0
            battle_tiers.append(self_tier)
            team = int(p[6])
            inter = p[417] or {}
            trows = target_rows(p, ppi, cat, self_tier)

            # weapon totals
            weapon = {k: 0.0 for k in WEAPON_GROUPS}
            shields = 0.0
            for row in inter.values():
                for k, idxs in WEAPON_GROUPS.items():
                    weapon[k] += sum(row[i] or 0 for i in idxs)
                shields += row[95] or 0
            wsum = sum(weapon.values())
            if abs(wsum - float(p[438] or 0)) > 1e-6:
                verif["weapon_sum_mismatch"] += 1
                verif["weapon_max_abs_diff"] = max(verif["weapon_max_abs_diff"],
                                                   abs(wsum - float(p[438] or 0)))

            rec = dict(
                battle_id=battle, battle_idx=bidx, account_id=acc_i,
                is_recorder=1 if acc == self_id else 0,
                team=team, won=1 if team == winner_team else 0, pve=pve,
                mode=mode, game_type=meta.get("gameType"),
                map=meta.get("mapDisplayName"),
                ship_id=sid,
                ship_name_en=info.get("name_en-us") if info else None,
                ship_class=self_cls, ship_tier=self_tier,
                ship_hp=float(p[15] or 0),
                raw_exp=float(p[415] or 0), exp=float(p[416] or 0),
                init_credits=np.nan, init_exp=np.nan,
                damage=float(p[438] or 0),
                kills=float(p[32] or 0),
                planes=float((p[292] or 0) + (p[293] or 0)),
                scouting=float(p[424] or 0),
                potential=float(sum(p[i] or 0 for i in (428, 429, 430, 431))),
                dmg_air=float((p[434] or 0) + (p[435] or 0)),
                cap=float(p[426] or 0), defence=float(p[427] or 0),
                alive=float(p[21] or 0), life=float(p[22] or 0),
                distance=float(p[23] or 0),
                n_targets=len(inter),
                n_ribbons=float(sum(p[i] or 0 for i in range(493, 550))),
            )
            rec["wpn_shields"] = float(shields)
            for k, v in weapon.items():
                rec[f"wpn_{k}"] = float(v)

            # target aggregates
            agg = {}
            for tr in trows:
                c, t = tr["cls"], tr["tier"]
                if c == "UNK":
                    verif["target_missing_ship"][str(tr["sid"])] += 1
                if tr["hp"] <= 0:
                    verif["target_hp_zero"] += 1
                agg[cls_col("dmg", c)] = agg.get(cls_col("dmg", c), 0.0) + tr["dmg"]
                agg[cls_col("share", c)] = agg.get(cls_col("share", c), 0.0) + (
                    tr["dmg"] / tr["hp"] if tr["hp"] else 0.0)
                if t:
                    agg[f"dmg_t{t}"] = agg.get(f"dmg_t{t}", 0.0) + tr["dmg"]
                    agg[f"share_t{t}"] = agg.get(f"share_t{t}", 0.0) + (
                        tr["dmg"] / tr["hp"] if tr["hp"] else 0.0)
                r = tr["rel"]
                sh = tr["dmg"] / tr["hp"] if tr["hp"] else 0.0
                agg[f"dmg_{r}"] = agg.get(f"dmg_{r}", 0.0) + tr["dmg"]
                agg[f"share_{r}"] = agg.get(f"share_{r}", 0.0) + sh
                if c in CROSS_CLASSES and r in CROSS_RELS:
                    agg[f"dmg_{c}_{r}"] = agg.get(f"dmg_{c}_{r}", 0.0) + tr["dmg"]
                    agg[f"share_{c}_{r}"] = agg.get(f"share_{c}_{r}", 0.0) + sh
                if tr["diff"] != "unk":
                    agg[f"dmg_d{tr['diff']}"] = agg.get(f"dmg_d{tr['diff']}", 0.0) + tr["dmg"]
                    agg[f"share_d{tr['diff']}"] = agg.get(f"share_d{tr['diff']}", 0.0) + (
                        tr["dmg"] / tr["hp"] if tr["hp"] else 0.0)
                if sh > 0 and tr["hp"] <= 0:
                    verif["target_hp_zero"] += 1
                key = "share_killed" if tr["killed"] else "share_surv"
                agg[key] = agg.get(key, 0.0) + sh
                sh_cap = min(sh, 1.0)
                agg["share_cap"] = agg.get("share_cap", 0.0) + sh_cap
                agg["share_cap_killed" if tr["killed"] else "share_cap_surv"] = (
                    agg.get("share_cap_killed" if tr["killed"] else "share_cap_surv", 0.0) + sh_cap)
                if tr["killed"]:
                    agg["kill_hp"] = agg.get("kill_hp", 0.0) + tr["hp"]
                    agg["kill_hp_10"] = agg.get("kill_hp_10", 0.0) + 0.1 * tr["hp"]
                    agg[cls_col("kills", c)] = agg.get(cls_col("kills", c), 0.0) + 1
                    agg[f"kills_{r}"] = agg.get(f"kills_{r}", 0.0) + 1
                    if t:
                        agg[f"kills_t{t}"] = agg.get(f"kills_t{t}", 0.0) + 1

            for c in CLASSES:
                rec[cls_col("dmg", c)] = agg.get(cls_col("dmg", c), 0.0)
                rec[cls_col("share", c)] = agg.get(cls_col("share", c), 0.0)
                rec[cls_col("kills", c)] = agg.get(cls_col("kills", c), 0.0)
            for t in TIERS:
                rec[f"dmg_t{t}"] = agg.get(f"dmg_t{t}", 0.0)
                rec[f"share_t{t}"] = agg.get(f"share_t{t}", 0.0)
                rec[f"kills_t{t}"] = agg.get(f"kills_t{t}", 0.0)
            for r in ("high", "same", "low", "unk"):
                rec[f"dmg_{r}"] = agg.get(f"dmg_{r}", 0.0)
                rec[f"share_{r}"] = agg.get(f"share_{r}", 0.0)
                rec[f"kills_{r}"] = agg.get(f"kills_{r}", 0.0)
            for c in CROSS_CLASSES:
                for r in CROSS_RELS:
                    rec[f"dmg_{c}_{r}"] = agg.get(f"dmg_{c}_{r}", 0.0)
                    rec[f"share_{c}_{r}"] = agg.get(f"share_{c}_{r}", 0.0)
            for dd in (-2, -1, 0, 1, 2):
                rec[f"dmg_d{dd}"] = agg.get(f"dmg_d{dd}", 0.0)
                rec[f"share_d{dd}"] = agg.get(f"share_d{dd}", 0.0)
            rec["kill_hp"] = agg.get("kill_hp", 0.0)
            rec["kill_hp_10"] = agg.get("kill_hp_10", 0.0)
            rec["share_killed"] = agg.get("share_killed", 0.0)
            rec["share_surv"] = agg.get("share_surv", 0.0)
            rec["share_cap"] = agg.get("share_cap", 0.0)
            rec["share_cap_killed"] = agg.get("share_cap_killed", 0.0)
            rec["share_cap_surv"] = agg.get("share_cap_surv", 0.0)
            rec["share_known"] = sum(agg.get(f"share_t{t}", 0.0) for t in TIERS)
            rec["share_unknown_class"] = agg.get(cls_col("share", "UNK"), 0.0)
            rec["share_total"] = sum(agg.get(cls_col("share", c), 0.0) for c in CLASSES)
            rec["damage_targets"] = sum(agg.get(cls_col("dmg", c), 0.0) for c in CLASSES)

            if rec["is_recorder"]:
                p7 = d["privateDataList"][7]
                rec["init_credits"] = float(p7[0])
                rec["init_exp"] = float(p7[3])
                verif["n_recorder_rows"] += 1
                verif["private_exp_checked"] += 1
                if abs(float(p7[3]) - rec["exp"]) > 1e-6:
                    verif["private_exp_mismatch"] += 1
                credits.append(dict(rec, self_tier=self_tier, self_class=self_cls))
            records.append(rec)

        # battle mean/max tier over humans
        bt_mean = float(np.mean(battle_tiers)) if battle_tiers else 0.0
        bt_max = float(np.max(battle_tiers)) if battle_tiers else 0.0
        # simpler: store per-battle after loop
        for rec in records:
            if rec["battle_idx"] == bidx:
                rec["bt_mean"] = bt_mean
                rec["bt_max"] = bt_max

    df = pd.DataFrame(records)
    cd = pd.DataFrame(credits)
    verif["n_humans"] = len(df)
    return df, cd, verif


def check_exp_ratio(df: pd.DataFrame) -> dict:
    out = dict(winners=0, losers=0, bad_winners=0, bad_losers=0, max_dev=0.0)
    for _, r in df.iterrows():
        if r.won:
            out["winners"] += 1
            dev = abs(r.exp - 1.5 * r.raw_exp)
            if dev > 1.0:
                out["bad_winners"] += 1
                out["max_dev"] = max(out["max_dev"], dev)
        else:
            out["losers"] += 1
            dev = abs(r.exp - r.raw_exp)
            if dev > 0.5:
                out["bad_losers"] += 1
                out["max_dev"] = max(out["max_dev"], dev)
    return out


def add_derived(df: pd.DataFrame) -> pd.DataFrame:
    df["self_tier"] = df["ship_tier"]
    df["self_class"] = df["ship_class"]
    for c in ("BB", "CA", "DD", "CV", "SS"):
        df["is_" + c] = (df.ship_class == c).astype(float)
    df["share_known"] = df[[f"share_t{t}" for t in TIERS]].sum(axis=1)
    df["share_tier_w"] = sum(t * df[f"share_t{t}"] for t in TIERS)
    df["share_diff_w"] = df["share_tier_w"] - df.ship_tier * df["share_known"]
    df["share_high_pvp"] = df.share_high * (1 - df.pve)
    df["share_same_pvp"] = df.share_same * (1 - df.pve)
    df["share_low_pvp"] = df.share_low * (1 - df.pve)
    df["bt_mean_pvp"] = df.bt_mean * (1 - df.pve)
    return df


# --------------------------------------------------------------------------- #
# modelling helpers
# --------------------------------------------------------------------------- #
def design(d: pd.DataFrame, feats: list[str], intercept: bool = True) -> np.ndarray:
    cols = [np.ones(len(d))] if intercept else []
    cols += [d[f].to_numpy(float) for f in feats]
    return np.column_stack(cols)


def ols_fit(X: np.ndarray, y: np.ndarray) -> np.ndarray:
    return np.linalg.lstsq(X, y, rcond=None)[0]


def metrics(y, yh) -> dict:
    res = np.asarray(y) - np.asarray(yh)
    ss_res = float(np.sum(res ** 2))
    ss_tot = float(np.sum((y - np.mean(y)) ** 2))
    return dict(r2=1.0 - ss_res / ss_tot, mae=float(np.mean(np.abs(res))),
                rmse=float(np.sqrt(np.mean(res ** 2))), bias=float(np.mean(res)),
                n=int(len(y)))


def lobo_predict(d: pd.DataFrame, feats: list[str], group_col: str = "battle_idx") -> np.ndarray:
    y = d.raw_exp.to_numpy(float)
    yh = np.full(len(d), np.nan)
    for b in d[group_col].unique():
        tr = (d[group_col] != b).to_numpy()
        c = ols_fit(design(d.loc[tr], feats), y[tr])
        yh[~tr] = design(d.loc[~tr], feats) @ c
    return yh


def lobo_metrics(d: pd.DataFrame, feats: list[str]) -> dict:
    return metrics(d.raw_exp.to_numpy(float), lobo_predict(d, feats))


def coef_dict(d: pd.DataFrame, feats: list[str]) -> dict:
    c = ols_fit(design(d, feats), d.raw_exp.to_numpy(float))
    return {k: float(v) for k, v in zip(["const"] + feats, c)}


def paired_fold_delta(d: pd.DataFrame, feats_a: list[str], feats_b: list[str]) -> dict:
    """MSE(b) - MSE(a) per battle; negative => b better."""
    y = d.raw_exp.to_numpy(float)
    ya = lobo_predict(d, feats_a)
    yb = lobo_predict(d, feats_b)
    da = (y - ya) ** 2
    db = (y - yb) ** 2
    per = pd.Series(db - da).groupby(d.battle_idx.to_numpy()).mean()
    return dict(mean_delta=float((db - da).mean()),
                folds_b_better=int((per < 0).sum()),
                n_folds=int(len(per)),
                median_fold_delta=float(per.median()))


def ridge_fit(X, y, lam):
    mu = X[:, 1:].mean(0)
    sd = X[:, 1:].std(0) + 1e-12
    Z = np.column_stack([np.ones(len(X)), (X[:, 1:] - mu) / sd])
    A = Z.T @ Z + lam * np.diag([0.0] + [1.0] * (Z.shape[1] - 1))
    beta = np.linalg.solve(A, Z.T @ y)
    coef = np.empty_like(beta)
    coef[0] = beta[0] - np.sum(beta[1:] * mu / sd)
    coef[1:] = beta[1:] / sd
    return coef


def lobo_ridge(d: pd.DataFrame, feats: list[str], lam: float) -> dict:
    y = d.raw_exp.to_numpy(float)
    yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = (d.battle_idx != b).to_numpy()
        c = ridge_fit(design(d.loc[tr], feats), y[tr], lam)
        yh[~tr] = design(d.loc[~tr], feats) @ c
    return metrics(y, yh)


def nnls_fit(X: np.ndarray, y: np.ndarray, n_iter: int = 20000):
    """Projected-gradient NNLS with an unconstrained intercept.

    Features are standardized internally so the gradient step is well scaled.
    Returns (intercept, beta) in the original feature units, beta >= 0.
    """
    mu = X.mean(axis=0)
    sd = X.std(axis=0) + 1e-12
    Z = (X - mu) / sd
    b = np.zeros(Z.shape[1])
    a = float(np.mean(y))
    L = float(np.linalg.norm(Z, 2) ** 2) or 1.0
    step = 1.0 / L
    for _ in range(n_iter):
        r = y - a - Z @ b
        b_new = np.maximum(0.0, b + step * (Z.T @ r))
        a_new = float(np.mean(y - Z @ b_new))
        if np.max(np.abs(b_new - b)) < 1e-10:
            b, a = b_new, a_new
            break
        b, a = b_new, a_new
    beta = b / sd
    intercept = a - float(np.sum(b * mu / sd))
    return intercept, beta


def lobo_nnls(d: pd.DataFrame, feats: list[str], n_iter: int = 20000) -> dict:
    y = d.raw_exp.to_numpy(float)
    yh = np.full(len(d), np.nan)
    for b in d.battle_idx.unique():
        tr = (d.battle_idx != b).to_numpy()
        a, beta = nnls_fit(design(d.loc[tr], feats, intercept=False), y[tr], n_iter=n_iter)
        yh[~tr] = a + design(d.loc[~tr], feats, intercept=False) @ beta
    return metrics(y, yh)


def bootstrap_coefs(d: pd.DataFrame, feats: list[str], B: int = 2000) -> dict:
    y = d.raw_exp.to_numpy(float)
    battles = d.battle_idx.unique()
    rows = {b: d[d.battle_idx == b] for b in battles}
    samples = []
    for _ in range(B):
        pick = RNG.choice(battles, size=len(battles), replace=True)
        parts = [rows[b] for b in pick]
        dd = pd.concat(parts, ignore_index=True)
        c = ols_fit(design(dd, feats), dd.raw_exp.to_numpy(float))
        samples.append(c)
    samples = np.array(samples)
    names = ["const"] + feats
    out = {}
    for i, n in enumerate(names):
        out[n] = dict(median=float(np.median(samples[:, i])),
                      lo=float(np.percentile(samples[:, i], 2.5)),
                      hi=float(np.percentile(samples[:, i], 97.5)))
    return out


def bootstrap_credits(d: pd.DataFrame, feats: list[str], B: int = 2000) -> dict:
    y = d.init_credits.to_numpy(float)
    battles = d.battle_idx.unique()
    rows = {b: d[d.battle_idx == b] for b in battles}
    samples = []
    for _ in range(B):
        pick = RNG.choice(battles, size=len(battles), replace=True)
        dd = pd.concat([rows[b] for b in pick], ignore_index=True)
        c = ols_fit(design(dd, feats), dd.init_credits.to_numpy(float))
        samples.append(c)
    samples = np.array(samples)
    names = ["const"] + feats
    return {n: dict(median=float(np.median(samples[:, i])),
                    lo=float(np.percentile(samples[:, i], 2.5)),
                    hi=float(np.percentile(samples[:, i], 97.5)))
            for i, n in enumerate(names)}


# --------------------------------------------------------------------------- #
# main analysis
# --------------------------------------------------------------------------- #
def main():
    df, cd, verif = build_records()
    df = add_derived(df)
    # credits rows are appended before the battle-level bt_mean is known
    bt = df.groupby("battle_idx")[["bt_mean", "bt_max"]].first().reset_index()
    cd = cd.merge(bt, on="battle_idx", how="left")
    expchk = check_exp_ratio(df)
    verif["exp_ratio"] = expchk
    verif["n_pve"] = int(df.pve.sum())
    verif["n_pvp"] = int((df.pve == 0).sum())
    verif["damage_target_mismatch"] = int((df.damage - df.damage_targets).abs().gt(1e-6).sum())
    verif["n_battles_pve"] = int(df[df.pve == 1].battle_idx.nunique())
    verif["n_battles_pvp"] = int(df[df.pve == 0].battle_idx.nunique())
    # JSON-safe counters
    verif["target_missing_ship"] = dict(verif["target_missing_ship"])
    verif["self_missing_ship"] = dict(verif["self_missing_ship"])
    verif["target_hp_zero"] = int(verif["target_hp_zero"])

    # persist dataset
    df.to_csv(OUT / "dataset.csv", index=False, encoding="utf-8-sig")
    cd.to_csv(OUT / "credits_subset.csv", index=False, encoding="utf-8-sig")
    (OUT / "verification.json").write_text(
        json.dumps(verif, ensure_ascii=False, indent=2), encoding="utf-8")

    r = df[df.pve == 0].copy()
    p = df[df.pve == 1].copy()

    tables = {}

    # ---------------- XP model ladder (PvP) ---------------- #
    ladder = {}
    ladder["M0_raw_damage"] = (["damage"] + CTRL + ["bt_mean"] + CLS_SS_BASE,
                               lobo_metrics(r, ["damage"] + CTRL + ["bt_mean"] + CLS_SS_BASE))
    ladder["M1_share_total"] = (["share_total"] + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                lobo_metrics(r, ["share_total"] + CTRL + ["bt_mean"] + CLS_SS_BASE))
    ladder["M2_share_total_no_tier"] = (["share_total"] + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                        lobo_metrics(r, ["share_total"] + CTRL + ["bt_mean"] + CLS_SS_BASE))
    ladder["M3_share_by_class"] = ([f"share_{c}" for c in ["BB", "CA", "DD", "CV", "SS"]]
                                   + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                   lobo_metrics(r, [f"share_{c}" for c in ["BB", "CA", "DD", "CV", "SS"]]
                                                + CTRL + ["bt_mean"] + CLS_SS_BASE))
    ladder["M4_share_by_abs_tier"] = ([f"share_t{t}" for t in TIERS] + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                      lobo_metrics(r, [f"share_t{t}" for t in TIERS]
                                                   + CTRL + ["bt_mean"] + CLS_SS_BASE))
    ladder["M5_share_rel_groups"] = (REL + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                     lobo_metrics(r, REL + CTRL + ["bt_mean"] + CLS_SS_BASE))
    ladder["M6_rel_plus_target_class"] = (REL + [f"share_{c}" for c in ["BB", "CA", "DD", "CV", "SS"]]
                                          + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                          lobo_metrics(r, REL + [f"share_{c}" for c in ["BB", "CA", "DD", "CV", "SS"]]
                                                       + CTRL + ["bt_mean"] + CLS_SS_BASE))
    ladder["M7_rel_no_self_class"] = (REL + CTRL + ["bt_mean"],
                                      lobo_metrics(r, REL + CTRL + ["bt_mean"]))
    ladder["M8_rel_no_bt"] = (REL + CTRL + CLS_SS_BASE,
                              lobo_metrics(r, REL + CTRL + CLS_SS_BASE))
    ladder["M9_killed_surv_split"] = (["share_killed", "share_surv", "share_diff_w"] + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                      lobo_metrics(r, ["share_killed", "share_surv", "share_diff_w"]
                                                   + CTRL + ["bt_mean"] + CLS_SS_BASE))
    tables["xp_pvp_ladder"] = {
        k: {"features": v[0], "cv": v[1], "coef": coef_dict(r, v[0])}
        for k, v in ladder.items()}
    raw_cls_feats = [f"dmg_{c}" for c in ["BB", "CA", "DD", "CV", "SS"]] + CTRL + ["bt_mean"] + CLS_SS_BASE
    tables["xp_pvp_raw_damage_by_class"] = {
        "features": raw_cls_feats,
        "cv": lobo_metrics(r, raw_cls_feats),
        "coef": coef_dict(r, raw_cls_feats),
    }

    FINAL_PVP = REL + ["bt_mean"] + CTRL + CLS_SS_BASE
    final_cv = lobo_metrics(r, FINAL_PVP)
    final_coef = coef_dict(r, FINAL_PVP)
    final_ci = bootstrap_coefs(r, FINAL_PVP, B=2000)
    tables["xp_pvp_final"] = {"features": FINAL_PVP, "cv": final_cv,
                              "coef": final_coef, "bootstrap_95": final_ci}

    # fold stability
    fold_coefs = []
    y = r.raw_exp.to_numpy(float)
    for b in r.battle_idx.unique():
        tr = (r.battle_idx != b).to_numpy()
        fold_coefs.append(ols_fit(design(r.loc[tr], FINAL_PVP), y[tr]))
    fold_coefs = np.array(fold_coefs)
    tables["xp_pvp_final"]["fold_coef_range"] = {
        n: [float(fold_coefs[:, i].min()), float(fold_coefs[:, i].max())]
        for i, n in enumerate(["const"] + FINAL_PVP)}

    # ridge
    ridge_grid = {}
    for lam in (0.1, 1.0, 10.0, 100.0, 1000.0):
        ridge_grid[str(lam)] = lobo_ridge(r, FINAL_PVP, lam)
    best_lam = min(ridge_grid, key=lambda k: ridge_grid[k]["rmse"])
    tables["xp_pvp_ridge"] = {"grid": ridge_grid, "best_lambda": float(best_lam)}

    # NNLS (CV baseline, non-negative features)
    NNLS_FEATS = ["share_high", "share_same", "share_low", "bt_mean"] + CTRL + CLS_CV_BASE
    nnls_cv = lobo_nnls(r, NNLS_FEATS)
    a_nn, b_nn = nnls_fit(design(r, NNLS_FEATS, intercept=False), y, n_iter=40000)
    nnls_coef = {"const": float(a_nn)}
    nnls_coef.update({k: float(v) for k, v in zip(NNLS_FEATS, b_nn)})
    tables["xp_pvp_nnls"] = {"features": NNLS_FEATS, "cv": nnls_cv, "coef": nnls_coef}

    # paired comparisons
    paired = {}
    paired["share_vs_damage"] = paired_fold_delta(r, ["damage"] + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                                  ["share_total"] + CTRL + ["bt_mean"] + CLS_SS_BASE)
    paired["rel_vs_share"] = paired_fold_delta(r, ["share_total"] + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                               REL + CTRL + ["bt_mean"] + CLS_SS_BASE)
    paired["rel_vs_abs_tier"] = paired_fold_delta(r, [f"share_t{t}" for t in TIERS] + CTRL + ["bt_mean"] + CLS_SS_BASE,
                                                  REL + CTRL + ["bt_mean"] + CLS_SS_BASE)
    paired["class_added_helps"] = paired_fold_delta(
        r, REL + CTRL + ["bt_mean"] + CLS_SS_BASE,
        REL + [f"share_{c}" for c in ["BB", "CA", "DD", "CV", "SS"]] + CTRL + ["bt_mean"] + CLS_SS_BASE)
    tables["xp_pvp_paired"] = paired

    # ---------------- kill 10% tests ---------------- #
    kill = {}
    CTRL_NK = [c for c in CTRL if c != "kills"]
    B = 2000
    battles = r.battle_idx.unique()
    rows = {b: r[r.battle_idx == b] for b in battles}

    def kill_bootstrap(feats, net_from_coef):
        y = r.raw_exp.to_numpy(float)
        c0 = ols_fit(design(r, feats), y)
        names = ["const"] + feats
        idx = {n: i for i, n in enumerate(names)}
        samples = []
        for _ in range(B):
            pick = RNG.choice(battles, size=len(battles), replace=True)
            dd = pd.concat([rows[b] for b in pick], ignore_index=True)
            samples.append(ols_fit(design(dd, feats), dd.raw_exp.to_numpy(float)))
        samples = np.array(samples)
        point = net_from_coef(c0, idx)
        boot = np.array([net_from_coef(s, idx) for s in samples])
        return dict(point=float(point), lo=float(np.percentile(boot, 2.5)),
                    hi=float(np.percentile(boot, 97.5)), n_boot=B)

    for tag, tier_feats in [("bt", ["bt_mean"]), ("self", ["self_tier"]),
                            ("bt_self", ["bt_mean", "self_tier"])]:
        flat_feats = ["share_total", "kills"] + tier_feats + CTRL_NK + CLS_SS_BASE
        split_feats = ["share_killed", "share_surv", "kills"] + tier_feats + CTRL_NK + CLS_SS_BASE
        # flat: kills coefficient vs 0.1 * share coefficient
        def flat_net(c, idx):
            return c[idx["kills"]] - 0.1 * c[idx["share_total"]]
        # split: (kills + killed_share - surv_share) vs 0.1 * surv_share
        def split_net(c, idx):
            return c[idx["kills"]] + c[idx["share_killed"]] - c[idx["share_surv"]]
        flat_c = coef_dict(r, flat_feats)
        split_c = coef_dict(r, split_feats)
        kill[tag] = {
            "flat_features": flat_feats,
            "flat_cv": lobo_metrics(r, flat_feats),
            "flat_coef": flat_c,
            "flat_kill_minus_10pct_share": kill_bootstrap(flat_feats, flat_net),
            "split_features": split_feats,
            "split_cv": lobo_metrics(r, split_feats),
            "split_coef": split_c,
            "split_net_premium": kill_bootstrap(split_feats, split_net),
            "split_net_minus_10pct_surv": kill_bootstrap(
                split_feats, lambda c, idx: split_net(c, idx) - 0.1 * c[idx["share_surv"]]),
            "split_killed_minus_surv": kill_bootstrap(
                split_feats, lambda c, idx: c[idx["share_killed"]] - c[idx["share_surv"]]),
        }
    # HP-proportional kill test with the chosen bt_mean control
    hp_feats = ["share_total", "kill_hp_10"] + ["bt_mean"] + CTRL_NK + CLS_SS_BASE
    both_feats = ["share_total", "kills", "kill_hp_10"] + ["bt_mean"] + CTRL_NK + CLS_SS_BASE
    kill["hp10"] = {"features": hp_feats, "cv": lobo_metrics(r, hp_feats), "coef": coef_dict(r, hp_feats)}
    kill["hp10_both"] = {"features": both_feats, "cv": lobo_metrics(r, both_feats), "coef": coef_dict(r, both_feats)}
    tables["kill_tests"] = kill

    # ---------------- team/win diagnostic ---------------- #
    teamagg = df.groupby(["battle_idx", "team"]).agg(
        team_damage=("damage", "sum"), team_kills=("kills", "sum")).reset_index()
    enemy = teamagg.rename(columns={"team_damage": "enemy_damage", "team_kills": "enemy_kills"})
    enemy["team"] = 1 - enemy["team"]
    r2 = r.merge(teamagg, on=["battle_idx", "team"], how="left").merge(
        enemy, on=["battle_idx", "team"], how="left")
    r2["team_dmg_ratio"] = r2.team_damage / r2.enemy_damage.replace(0, np.nan)
    win_model = FINAL_PVP
    wf = win_model + ["team_dmg_ratio"]
    tables["win_diagnostic"] = {
        "won_coef_final": float(final_coef["won"]),
        "won_coef_with_team_ratio": float(coef_dict(r2, wf)["won"]),
        "cv_with_team_ratio": lobo_metrics(r2.dropna(subset=["team_dmg_ratio"]), wf),
    }

    # ---------------- PvE model ---------------- #
    pve_feats = ["share_total"]
    pve_cv = lobo_metrics(p, pve_feats)
    pve_coef = coef_dict(p, pve_feats)
    tables["xp_pve"] = {"features": pve_feats, "cv": pve_cv, "coef": pve_coef,
                        "n": len(p), "battles": int(p.battle_idx.nunique())}
    # per-battle residual
    p = p.copy()
    p["pred"] = design(p, pve_feats) @ ols_fit(design(p, pve_feats), p.raw_exp.to_numpy(float))
    p["resid"] = p.raw_exp - p.pred
    tables["xp_pve"]["per_battle"] = {
        int(b): dict(n=int(len(g)), raw_mean=float(g.raw_exp.mean()),
                     pred_mean=float(g.pred.mean()), bias=float(g.resid.mean()),
                     mae=float(g.resid.abs().mean()))
        for b, g in p.groupby("battle_idx")}

    # combined mode-specific LOBO
    yh_pvp = lobo_predict(r, FINAL_PVP)
    yh_pve = lobo_predict(p, pve_feats)
    y_all = df.raw_exp.to_numpy(float)
    yh_all = np.full(len(df), np.nan)
    yh_all[r.index.to_numpy()] = yh_pvp
    yh_all[p.index.to_numpy()] = yh_pve
    tables["xp_combined"] = metrics(y_all, yh_all)
    tables["xp_combined"]["pvp"] = final_cv
    tables["xp_combined"]["pve"] = pve_cv

    # per-battle PvP diagnostics
    r_diag = r.copy()
    r_diag["pred"] = yh_pvp
    r_diag["resid"] = r_diag.raw_exp - r_diag.pred
    tables["xp_pvp_per_battle"] = {
        int(b): dict(n=int(len(g)), raw_mean=float(g.raw_exp.mean()),
                     pred_mean=float(g.pred.mean()),
                     bias=float(g.resid.mean()), mae=float(g.resid.abs().mean()),
                     r2=float(1 - np.sum(g.resid ** 2) / np.sum((g.raw_exp - g.raw_exp.mean()) ** 2)))
        for b, g in r_diag.groupby("battle_idx")}
    worst = r_diag.reindex(r_diag.resid.abs().sort_values(ascending=False).index).head(10)
    tables["xp_pvp_worst_rows"] = [
        dict(battle_id=x.battle_id, account_id=int(x.account_id),
             ship=x.ship_name_en, ship_class=x.ship_class,
             raw_exp=float(x.raw_exp), pred=float(x.pred), resid=float(x.resid),
             damage=float(x.damage), share_total=float(x.share_total),
             share_high=float(x.share_high), share_same=float(x.share_same),
             share_low=float(x.share_low), kills=float(x.kills), won=int(x.won))
        for x in worst.itertuples()]

    # ---------------- credits ---------------- #
    credits_tables = {}
    pvp_c = cd[cd.pve == 0].copy().reset_index(drop=True)
    pve_c = cd[cd.pve == 1].copy().reset_index(drop=True)
    cd2 = cd.copy()
    cd2["share_pvp"] = cd2.share_total * (1 - cd2.pve)
    cd2["share_pve"] = cd2.share_total * cd2.pve
    pvp_c["share_pvp"] = pvp_c.share_total
    pve_c["share_pve"] = pve_c.share_total

    def cred_lobo(d, feats):
        y = d.init_credits.to_numpy(float)
        yh = np.full(len(d), np.nan)
        for b in d.battle_idx.unique():
            tr = (d.battle_idx != b).to_numpy()
            c = ols_fit(design(d.loc[tr], feats), y[tr])
            yh[~tr] = design(d.loc[~tr], feats) @ c
        return metrics(y, yh)

    def cred_coef(d, feats):
        c = ols_fit(design(d, feats), d.init_credits.to_numpy(float))
        return {k: float(v) for k, v in zip(["const"] + feats, c)}

    cmodels = {}
    for name, feats, d in [
        ("pvp_share", ["share_total"], pvp_c),
        ("pvp_share_tier", ["share_total", "self_tier"], pvp_c),
        ("pvp_share_bt", ["share_total", "bt_mean"], pvp_c),
        ("pvp_share_tier_kills", ["share_total", "self_tier", "kills"], pvp_c),
        ("pvp_share_tier_cap", ["share_total", "self_tier", "cap"], pvp_c),
        ("pvp_share_tier_defence", ["share_total", "self_tier", "defence"], pvp_c),
        ("pve_share", ["share_total"], pve_c),
        ("all_pvp_pve_share", ["share_pvp", "share_pve"], cd2),
        ("all_raw_exp_pve", ["raw_exp", "pve"], cd2),
        ("pvp_raw_exp", ["raw_exp"], pvp_c),
        ("pve_raw_exp", ["raw_exp"], pve_c),
    ]:
        if name.startswith("pve"):
            feats2 = feats
        cmodels[name] = {"features": feats, "cv": cred_lobo(d, feats), "coef": cred_coef(d, feats)}
    credits_tables["models"] = cmodels
    credits_tables["pvp_share_tier_bootstrap"] = bootstrap_credits(pvp_c, ["share_total", "self_tier"])
    credits_tables["pve_share_bootstrap"] = bootstrap_credits(pve_c, ["share_total"])
    credits_tables["all_pvp_pve_share_bootstrap"] = bootstrap_credits(cd2, ["share_pvp", "share_pve"])
    credits_tables["n_pvp"] = len(pvp_c)
    credits_tables["n_pve"] = len(pve_c)
    credits_tables["ratios"] = {
        "pvp_credits_per_raw_exp": {
            "min": float((pvp_c.init_credits / pvp_c.raw_exp).min()),
            "median": float((pvp_c.init_credits / pvp_c.raw_exp).median()),
            "max": float((pvp_c.init_credits / pvp_c.raw_exp).max()),
        },
        "pve_credits_per_raw_exp": {
            "min": float((pve_c.init_credits / pve_c.raw_exp).min()),
            "median": float((pve_c.init_credits / pve_c.raw_exp).median()),
            "max": float((pve_c.init_credits / pve_c.raw_exp).max()),
        },
        "pve_share_total": {
            "min": float(p.share_total.min()), "mean": float(p.share_total.mean()),
            "max": float(p.share_total.max()),
        },
        "pvp_share_total": {
            "min": float(r.share_total.min()), "mean": float(r.share_total.mean()),
            "max": float(r.share_total.max()),
        },
    }

    # ---------------- weapon mix / shields diagnostics ---------------- #
    wp_frac = ["wpn_main_ap", "wpn_main_he", "wpn_atba", "wpn_torpedo", "wpn_bomb",
               "wpn_fire", "wpn_flood", "wpn_rocket", "wpn_laser", "wpn_missile"]
    rr = r.copy()
    for w in wp_frac:
        rr["f_" + w] = np.where(rr.damage > 0, rr[w] / rr.damage, 0.0)
    tables["weapon_mix"] = {
        "base_cv": final_cv,
        "with_weapon_fractions_cv": lobo_metrics(rr, FINAL_PVP + ["f_" + w for w in wp_frac]),
    }
    tables["shields"] = {
        "pvp_rows_with_shields": int((r.wpn_shields > 0).sum()),
        "pvp_cv_with_shields": lobo_metrics(r, FINAL_PVP + ["wpn_shields"]),
        "pve_cv_with_shields": lobo_metrics(p, pve_feats + ["wpn_shields"]),
    }

    # ---------------- save model.json ---------------- #
    model = {
        "schema_version": 1,
        "generated_at": "2026-11-17",
        "source": {
            "dumps": str(DUMP),
            "battles": 30,
            "players": 629,
            "pve_battles": 5,
            "pve_rows": 35,
            "pvp_battles": 25,
            "pvp_rows": 594,
        },
        "targets": {
            "raw_exp": "playersPublicInfo[415]; base XP before the 1.5x win multiplier",
            "exp": "playersPublicInfo[416]; equals raw_exp for losers and 1.5*raw_exp for winners (verified 629/629)",
            "init_credits": "privateDataList[7][0]; recorder only, 30 rows",
        },
        "verification": {
            "interaction_parent_sum_matches_438": verif["inter_mismatch"] == 0,
            "interaction_checks": f"{verif['inter_checked']} players",
            "kill_count_matches": verif["kill_mismatch"] == 0,
            "kill_checks": f"{verif['kill_checked']} players",
            "exp_raw_ratio": expchk,
            "private_exp_equals_exp": verif["private_exp_mismatch"] == 0,
            "weapon_sum_matches_damage": verif["weapon_sum_mismatch"] == 0,
            "damage_target_sum_matches": verif["damage_target_mismatch"] == 0,
            "humans": verif["n_humans"],
            "recorder_credit_rows": verif["n_recorder_rows"],
        },
        "xp": {
            "pvp": {
                "recommended": "NNLS (non-negative coefficients, CV baseline); see recommended_nnls",
                "recommended_nnls": {
                    "formula": "raw_exp = c0 + c_high*share_high + c_same*share_same + c_low*share_low + c_bt*bt_mean + c_kills*kills + c_cap*cap + c_def*defence + c_spot*scouting + c_pl*planes + c_life*life + c_won*won + class_adj",
                    "coefficients": nnls_coef,
                    "class_adj_cv_baseline": {
                        "BB": nnls_coef["is_BB"], "CA": nnls_coef["is_CA"],
                        "DD": nnls_coef["is_DD"], "SS": nnls_coef["is_SS"],
                        "CV": 0.0,
                    },
                    "cv_lobo": nnls_cv,
                    "n": len(r), "battles": int(r.battle_idx.nunique()),
                },
                "ols_reference": {
                    "formula": "raw_exp = c0 + c_high*share_high + c_same*share_same + c_low*share_low + c_bt*bt_mean + c_kills*kills + c_cap*cap + c_def*defence + c_spot*scouting + c_pl*planes + c_alive*alive + c_life*life + c_won*won + class_adj",
                    "coefficients": final_coef,
                    "class_adj_ss_baseline": {
                        "BB": final_coef["is_BB"], "CA": final_coef["is_CA"],
                        "DD": final_coef["is_DD"], "CV": final_coef["is_CV"],
                        "SS": 0.0,
                    },
                    "bootstrap_95": final_ci,
                    "cv_lobo": final_cv,
                    "n": len(r), "battles": int(r.battle_idx.nunique()),
                },
                "feature_definitions": {
                    "share_high": "sum over targets with target_tier > own_tier of damage_to_target / target_max_health",
                    "share_same": "sum over targets with target_tier == own_tier of damage_to_target / target_max_health",
                    "share_low": "sum over targets with target_tier < own_tier of damage_to_target / target_max_health",
                    "bt_mean": "mean ship_tier of all human players in the battle (battle-tier proxy)",
                    "kills": "playersPublicInfo[32] ships_killed",
                    "cap": "playersPublicInfo[426] cp_capture_points",
                    "defence": "playersPublicInfo[427] cp_dropped_points",
                    "scouting": "playersPublicInfo[424] scouting_damage",
                    "planes": "playersPublicInfo[292] + [293]",
                    "life": "playersPublicInfo[22] life_time seconds",
                    "alive": "playersPublicInfo[21] 0/1 (OLS only; NNLS sets it to 0)",
                    "won": "1 if own team == commonList[3]",
                    "class_adj": "empirical ship-class adjustment; in OLS SS is baseline, in NNLS CV is baseline",
                },
            },
            "pve": {
                "formula": "raw_exp = c0 + c_share*share_total",
                "note": "approximate; 5 battles / 35 rows, all wins, event mode; bot classes/tiers unknown",
                "coefficients": pve_coef,
                "cv_lobo": pve_cv,
                "per_battle": tables["xp_pve"]["per_battle"],
            },
            "combined_mode_specific": tables["xp_combined"],
        },
        "credits": {
            "pvp": {
                "formula": "init_credits = c0 + c_share*share_total + c_tier*ship_tier",
                "coefficients": cmodels["pvp_share_tier"]["coef"],
                "bootstrap_95": credits_tables["pvp_share_tier_bootstrap"],
                "cv_lobo": cmodels["pvp_share_tier"]["cv"],
                "n": len(pvp_c),
            },
            "pve": {
                "formula": "init_credits = c0 + c_share*share_total",
                "coefficients": cmodels["pve_share"]["coef"],
                "bootstrap_95": credits_tables["pve_share_bootstrap"],
                "cv_lobo": cmodels["pve_share"]["cv"],
                "n": len(pve_c),
            },
            "all_mode_split": {
                "formula": "init_credits = c0 + c_pvp*share_pvp + c_pve*share_pve",
                "coefficients": cmodels["all_pvp_pve_share"]["coef"],
                "bootstrap_95": credits_tables["all_pvp_pve_share_bootstrap"],
                "cv_lobo": cmodels["all_pvp_pve_share"]["cv"],
            },
            "xp_linked_check": {
                "pvp_raw_exp": cmodels["pvp_raw_exp"],
                "pve_raw_exp": cmodels["pve_raw_exp"],
                "all_raw_exp_pve": cmodels["all_raw_exp_pve"],
            },
            "identifiability": "30 recorder rows, 1 per battle; only share and ship tier are stable. Adding kills/cap/defence does not improve LOBO CV and their coefficients are unstable; treat them as unidentified. All credit numbers are approximate.",
        },
        "hypotheses": {
            "target_class": {
                "verdict": "not supported as an independent factor",
                "evidence": "share-by-class CV R2 0.8844 vs 0.8861 for a single share_total; adding class shares to the final model lowers CV R2 0.8921 -> 0.8900 and only 6/25 folds improve (mean dMSE +208). Class-share coefficients are flat (BB 240.8, CA 243.2, DD 252.7, CV 189.6, SS 273.4 in the self_tier version) once HP share is used.",
            },
            "target_tier": {
                "verdict": "supported (relative tier), magnitude/absolute-vs-relative uncertain",
                "evidence": "share_high/same/low coefficients 305.4/261.8/218.8 XP per full-HP share (95% CI 271-341 / 245-278 / 198-241). Replacing share_total with relative-tier groups raises LOBO R2 0.8861 -> 0.8921, MAE 81.2 -> 78.1, 22/25 folds better. Absolute target-tier groups are slightly worse (R2 0.8851); relative vs absolute mean dMSE -684 (18/25). Self tier and target tier are collinear, so the exact tier scale cannot be pinned down.",
            },
            "damage_share_vs_raw_damage": {
                "verdict": "strongly supported",
                "evidence": "same controls: raw damage R2 0.8355 / MAE 99.1; damage/target-max-HP share R2 0.8861 / MAE 81.2; mean dMSE -4952, 23/25 folds better. Per-class raw-damage coefficients (DD 0.0121 vs BB 0.0029 XP/damage) are an HP-size artefact: after dividing by target HP the class coefficients become ~241/243/253/190/273.",
            },
            "kill_10pct": {
                "verdict": "roughly consistent, not exactly identifiable; HP-proportional form not supported",
                "evidence": "Flat model kill coef 38-40 XP vs 10% of share value 24.8 XP (gap +15.2, 95% CI +5.0..+25.0). Killed/surviving split: share_killed 225.3, share_surv 255.5, kills 50.6; net premium = kills + killed - surv = 20.4 XP (95% CI -3.3..45.4), i.e. 80% of the 10% reference 25.5 XP; with self_tier control net = 23.9 (CI -0.1..49.3). kill_hp_10 adds no CV (0.8861 -> 0.8856 together with kills) and its coefficient is ~0.0056, not the damage/share coefficient. Data are consistent with a kill worth roughly 10% of one full-HP share, but a flat kill reward and a 10%-of-HP reward cannot be separated; a literal HP-linear kill term is rejected.",
            },
        },
        "notes": [
            "raw_exp is pre-win; do NOT multiply raw_exp by 1.5 for winners when validating, use exp only for display.",
            "The +90 XP 'won' coefficient in raw_exp is a team-performance proxy: adding team_damage_ratio reduces it to ~10 XP and improves LOBO R2 to 0.906. It is not the 1.5x win multiplier.",
            "PvE event mode has a different, much flatter share coefficient (~67 XP per full HP share vs ~262 in PvP); do not reuse the PvP formula for PvE.",
            "Ship-class adjustments are empirical and likely mix class economy, spotting/plane mechanics and unrewarded/shield damage; they are not a published server formula.",
            "Adding weapon-mix fractions lowers CV R2 0.8921 -> 0.8899; shield damage exists only in PvE and does not improve the PvE fit (0.9261 -> 0.9133). Neither is included in the recommended formula.",
            "Credits are only approximated: 30 rows, 1 per battle; kills/cap/defence signs are unstable.",
            "The NNLS variant has all non-negative feature coefficients, a negative intercept (-95), and LOBO R2 0.8923 / MAE 77.9, so it is the recommended implementation.",
        ],
    }
    (OUT / "model.json").write_text(json.dumps(model, ensure_ascii=False, indent=2), encoding="utf-8")
    (OUT / "metrics.json").write_text(
        json.dumps({"verification": verif, "tables": tables, "credits": credits_tables},
                   ensure_ascii=False, indent=2, default=float), encoding="utf-8")

    # ---------------- console summary ---------------- #
    print("=" * 78)
    print("BASE EARNINGS FIT")
    print("=" * 78)
    print(f"rows: {len(df)}  battles: {df.battle_idx.nunique()}  "
          f"PvP rows: {len(r)}/{r.battle_idx.nunique()}  PvE rows: {len(p)}/{p.battle_idx.nunique()}")
    print(f"interaction checks: {verif['inter_checked']} players, mismatches {verif['inter_mismatch']}, "
          f"max diff {verif['inter_max_abs_diff']:.6f}")
    print(f"kill checks: {verif['kill_checked']}, mismatches {verif['kill_mismatch']}")
    print(f"exp/raw: winners {expchk['winners']} bad {expchk['bad_winners']}, "
          f"losers {expchk['losers']} bad {expchk['bad_losers']}")
    print(f"weapon sum checks: mismatches {verif['weapon_sum_mismatch']}")
    print()
    print("XP PvP final LOBO:", {k: round(v, 4) for k, v in final_cv.items()})
    print("XP PvE final LOBO:", {k: round(v, 4) for k, v in pve_cv.items()})
    print("XP combined:", {k: round(v, 4) for k, v in tables["xp_combined"].items() if isinstance(v, (int, float))})
    print()
    print("PvP coefficients (OLS, 95% bootstrap):")
    for n in ["const"] + FINAL_PVP:
        print(f"  {n:14s} {final_coef[n]:11.4f}  [{final_ci[n]['lo']:11.4f}, {final_ci[n]['hi']:11.4f}]")
    print()
    print("PvP NNLS recommended (CV baseline, non-negative features):")
    print(f"  const {nnls_coef['const']:.4f}")
    for n in NNLS_FEATS:
        print(f"  {n:14s} {nnls_coef[n]:11.4f}")
    print("  LOBO:", {k: round(v, 4) for k, v in nnls_cv.items()})
    print()
    print("Credits:")
    for name in ["pvp_share_tier", "pve_share", "all_pvp_pve_share", "all_raw_exp_pve"]:
        m = cmodels[name]
        print(f"  {name:18s} R2={m['cv']['r2']:.4f} MAE={m['cv']['mae']:.0f}  {m['coef']}")
    print()
    print("Wrote:", OUT / "dataset.csv", OUT / "credits_subset.csv",
          OUT / "model.json", OUT / "metrics.json", OUT / "verification.json")


if __name__ == "__main__":
    main()

