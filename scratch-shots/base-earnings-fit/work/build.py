#!/usr/bin/env python3
"""Build the base-earnings dataset from 30 demo settlement dumps.

Outputs work/dataset_build.csv (all human players) and work/credits_build.csv.
This is exploratory; the final self-contained script is fit_base_earnings.py.
"""
from __future__ import annotations

import json
import os
from pathlib import Path

import numpy as np
import pandas as pd

ROOT = Path(r"D:\source\dsh\NeoApeRadar")
DUMP = ROOT / "scratch-shots" / "formula-fit" / "dump"
CATALOG = ROOT / "crates" / "infrastructure" / "resources" / "ships.json"
WORK = ROOT / "scratch-shots" / "base-earnings-fit" / "work"

# interaction parent damage fields (sum == playersPublicInfo[438])
PARENTS = [49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 65, 66,
           70, 71, 72, 73, 74, 75, 76, 80, 84, 85, 86, 87, 88, 89, 90, 91,
           92, 94]
WEAPON_GROUPS = {
    "main_ap": [49], "main_cs": [50], "main_he": [51],
    "atba": [52, 53, 54, 55, 56, 57],
    "torpedo": [58, 59, 60],
    "bomb": [61, 66],
    "fire": [70], "ram": [71], "flood": [72],
    "dbomb": [65, 73, 74], "sea_mine": [75],
    "rocket": [76],
    "skip": [80],
    "other": [84],
    "laser": [85, 86, 87, 88, 89],
    "event": [90, 91, 92],
    "missile": [94],
}
CLASS_MAP = {"Battleship": "BB", "Cruiser": "CA", "Destroyer": "DD",
             "AirCarrier": "CV", "Submarine": "SS"}
CLASSES = ["BB", "CA", "DD", "CV", "SS", "UNK"]
TIERS = list(range(1, 12))


def load_catalog():
    raw = json.loads(CATALOG.read_text(encoding="utf-8"))["ships"]
    return {int(k): v for k, v in raw.items()}


def battle_files():
    out = []
    for path in sorted(DUMP.glob("*.json")):
        if path.name.endswith(".meta.json"):
            continue
        out.append(path)
    return out


def target_rows(player, ppi, cat, self_tier):
    inter = player[417] or {}
    rows = []
    for enemy_id, row in inter.items():
        enemy = ppi.get(str(enemy_id))
        if enemy is None:
            continue
        dmg = float(sum(row[i] for i in PARENTS))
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
                         diff=diff, killed=1 if row[2] else 0))
    return rows


def main():
    cat = load_catalog()
    records = []
    cred_records = []
    for bidx, path in enumerate(battle_files()):
        d = json.loads(path.read_text(encoding="utf-8"))
        meta = json.loads(path.with_suffix(".meta.json").read_text(encoding="utf-8"))
        ppi = d["playersPublicInfo"]
        self_id = str(d["accountDBID"])
        winner_team = int(d["commonList"][3])
        mode = int(d["commonList"][12])
        n_bots = sum(1 for k, v in ppi.items() if str(v[1]).startswith("IDS_"))
        pve = 1 if (meta.get("gameType") == "EventBattle" or n_bots > 0) else 0
        battle = path.stem

        # catalog lookup for all players
        for acc, p in ppi.items():
            acc_i = int(acc)
            if acc_i <= 0:
                continue
            sid = int(p[7])
            info = cat.get(sid, {})
            self_cls = CLASS_MAP.get(info.get("type"), "UNK") if info else "UNK"
            self_tier = int(info["tier"]) if info else 0
            team = int(p[6])
            inter = p[417] or {}
            trows = target_rows(p, ppi, cat, self_tier)
            weapon = {k: 0.0 for k in WEAPON_GROUPS}
            shields = 0.0
            for row in inter.values():
                for k, idxs in WEAPON_GROUPS.items():
                    weapon[k] += sum(row[i] or 0 for i in idxs)
                shields += row[95] or 0

            rec = dict(
                battle=battle, battle_idx=bidx, account=acc_i,
                is_self=1 if acc == self_id else 0,
                team=team, won=1 if team == winner_team else 0, pve=pve,
                mode=mode, game_type=meta.get("gameType"),
                map=meta.get("mapDisplayName"),
                self_ship_id=sid,
                self_ship_en=info.get("name_en-us") if info else None,
                self_class=self_cls, self_tier=self_tier,
                self_hp=float(p[15] or 0),
                raw_exp=float(p[415] or 0), exp=float(p[416] or 0),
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
                damage_shields=float(shields),
            )
            for k, v in weapon.items():
                rec[f"wpn_{k}"] = float(v)
            rec["wpn_shields"] = float(shields)
            # target aggregates
            agg = {}
            for tr in trows:
                c, t = tr["cls"], tr["tier"]
                for key in (f"dmg_{c}", f"share_{c}"):
                    agg[key] = agg.get(key, 0.0)
                agg[f"dmg_{c}"] += tr["dmg"]
                agg[f"share_{c}"] += tr["dmg"] / tr["hp"] if tr["hp"] else 0.0
                if t:
                    for key in (f"dmg_t{t}", f"share_t{t}"):
                        agg[key] = agg.get(key, 0.0)
                    agg[f"dmg_t{t}"] += tr["dmg"]
                    agg[f"share_t{t}"] += tr["dmg"] / tr["hp"] if tr["hp"] else 0.0
                r = tr["rel"]
                agg[f"dmg_{r}"] = agg.get(f"dmg_{r}", 0.0) + tr["dmg"]
                agg[f"share_{r}"] = agg.get(f"share_{r}", 0.0) + (tr["dmg"] / tr["hp"] if tr["hp"] else 0.0)
                if tr["diff"] != "unk":
                    for key in (f"dmg_d{tr['diff']}", f"share_d{tr['diff']}"):
                        agg[key] = agg.get(key, 0.0)
                    agg[f"dmg_d{tr['diff']}"] += tr["dmg"]
                    agg[f"share_d{tr['diff']}"] += tr["dmg"] / tr["hp"] if tr["hp"] else 0.0
                # split damage share by whether the target died
                sh = tr["dmg"] / tr["hp"] if tr["hp"] else 0.0
                key = "share_killed" if tr["killed"] else "share_surv"
                agg[key] = agg.get(key, 0.0) + sh
                sh_cap = min(sh, 1.0)
                agg["share_cap"] = agg.get("share_cap", 0.0) + sh_cap
                keyc = "share_cap_killed" if tr["killed"] else "share_cap_surv"
                agg[keyc] = agg.get(keyc, 0.0) + sh_cap
                if tr["killed"]:
                    agg["kill_hp"] = agg.get("kill_hp", 0.0) + tr["hp"]
                    agg["kill_hp_10"] = agg.get("kill_hp_10", 0.0) + 0.1 * tr["hp"]
                    agg[f"kills_{c}"] = agg.get(f"kills_{c}", 0.0) + 1
                    if t:
                        agg[f"kills_t{t}"] = agg.get(f"kills_t{t}", 0.0) + 1
            for c in CLASSES:
                rec[f"dmg_{c}"] = agg.get(f"dmg_{c}", 0.0)
                rec[f"share_{c}"] = agg.get(f"share_{c}", 0.0)
                rec[f"kills_{c}"] = agg.get(f"kills_{c}", 0.0)
            for t in TIERS:
                rec[f"dmg_t{t}"] = agg.get(f"dmg_t{t}", 0.0)
                rec[f"share_t{t}"] = agg.get(f"share_t{t}", 0.0)
                rec[f"kills_t{t}"] = agg.get(f"kills_t{t}", 0.0)
            for r in ("high", "same", "low", "unk"):
                rec[f"dmg_{r}"] = agg.get(f"dmg_{r}", 0.0)
                rec[f"share_{r}"] = agg.get(f"share_{r}", 0.0)
            for dd in (-2, -1, 0, 1, 2):
                rec[f"dmg_d{dd}"] = agg.get(f"dmg_d{dd}", 0.0)
                rec[f"share_d{dd}"] = agg.get(f"share_d{dd}", 0.0)
            rec["share_killed"] = agg.get("share_killed", 0.0)
            rec["share_surv"] = agg.get("share_surv", 0.0)
            rec["share_cap"] = agg.get("share_cap", 0.0)
            rec["share_cap_killed"] = agg.get("share_cap_killed", 0.0)
            rec["share_cap_surv"] = agg.get("share_cap_surv", 0.0)
            rec["kill_hp"] = agg.get("kill_hp", 0.0)
            rec["kill_hp_10"] = agg.get("kill_hp_10", 0.0)
            rec["share_total"] = sum(agg.get(f"share_{c}", 0.0) for c in CLASSES)
            rec["dmg_sum_targets"] = sum(agg.get(f"dmg_{c}", 0.0) for c in CLASSES)
            records.append(rec)

            if rec["is_self"]:
                p7 = d["privateDataList"][7]
                cred_records.append(dict(
                    battle=battle, battle_idx=bidx, account=acc_i, pve=pve,
                    mode=mode, won=rec["won"], map=rec["map"],
                    self_class=self_cls, self_tier=self_tier,
                    raw_exp=rec["raw_exp"], exp=rec["exp"],
                    init_credits=float(p7[0]), init_exp=float(p7[3]),
                    damage=rec["damage"], kills=rec["kills"], cap=rec["cap"],
                    defence=rec["defence"], scouting=rec["scouting"],
                    planes=rec["planes"], potential=rec["potential"],
                    alive=rec["alive"], life=rec["life"],
                    share_total=rec["share_total"],
                    kill_hp_10=rec["kill_hp_10"],
                    dmg_BB=rec["dmg_BB"], dmg_CA=rec["dmg_CA"],
                    dmg_DD=rec["dmg_DD"], dmg_CV=rec["dmg_CV"],
                    dmg_high=rec["dmg_high"], dmg_same=rec["dmg_same"],
                    dmg_low=rec["dmg_low"],
                    damage_shields=rec["wpn_shields"],
                    **{f"wpn_{k}": rec[f"wpn_{k}"] for k in WEAPON_GROUPS},
                ))

    df = pd.DataFrame(records)
    cd = pd.DataFrame(cred_records)
    WORK.mkdir(parents=True, exist_ok=True)
    df.to_csv(WORK / "dataset_build.csv", index=False, encoding="utf-8-sig")
    cd.to_csv(WORK / "credits_build.csv", index=False, encoding="utf-8-sig")
    print("players", len(df), "battles", df.battle.nunique(), "pve", int(df.pve.sum()))
    print("self rows", int(df.is_self.sum()), "credits rows", len(cd))
    print("raw_exp sum mismatch", (df.damage.sum()))
    print("won counts", df.won.value_counts().to_dict())
    print(df[["damage", "kills", "cap", "defence", "scouting", "planes",
              "potential", "raw_exp", "exp", "share_total", "kill_hp_10"]].describe().round(2).to_string())


if __name__ == "__main__":
    main()



