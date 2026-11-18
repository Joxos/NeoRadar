#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
NeoApeRadar 结算页「银币与经验」公式拟合 / 30 局校验脚本。

用法（不要装包，用仓库给出的 Python）：
  C:\\Users\\xyg\\.dsh\\dsh-runtimes\\dsh-primary-runtime\\dependencies\\python\\python.exe analyze_economy.py

输入：同目录 dump/ 下的 30 份结算 JSON + 30 份 meta.json（dump_results_json 例子的产物）
输出：per-battle.csv、formulas.json（覆盖写）

所有下标来自 docs/replay-demo-structure.md 的 3.5/3.5.1 与 3.3 字段表，
并用截图局（20261116_235536_...Estuary）的 UI 数字做了端到端反例校验。
"""
from __future__ import annotations

import csv
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DUMP_DIR = HERE / "dump"

# ---------------------------------------------------------------- indices --
# privateDataList
PD_PREMIUM_TYPE = 4          # 0/1/2；本批 30 局全为 2
PD_INIT = 7                  # [credits, credits_penalty, exp_penalty, exp, credits_compensation]
PD_COMMON = 8                # 32 项
PD_SUBTOTAL = 9              # 6 项 {base, mod, sse}

# common_economics[32]
CE_REPAIR_LIST = 0
CE_REPAIR_CREDITS = 1
CE_REPAIR_FACTOR = 2
CE_LOAD_LIST = 3
CE_LOAD_CREDITS = 4
CE_CAMO_CREDITS = 5
CE_CAMO_GOLD = 6
CE_CAMO_LIST = 7
CE_SIGNALS_LIST = 8
CE_SIGNALS_CREDITS = 9
CE_BOOST_LIST = 10
CE_BOOST_CREDITS = 11
CE_BOOST_GOLD = 12
CE_DEFICIT_LIST = 13
CE_SHIP_SERVICE_ENABLED = 14
CE_CREDITS_ENABLED = 15
CE_EXP_ENABLED = 16
CE_CREW_EXP_ENABLED = 17
CE_FREE_EXP_ENABLED = 18
CE_ACC_ENABLED = 19
CE_CLAN_ENABLED = 20
CE_FREE_EXP_FACTOR = 21
CE_PREMIUM_CREDITS_FACTOR = 22
CE_PREMIUM_EXP_FACTOR = 23
CE_WOWS_PREMIUM_CREDITS_FACTOR = 24
CE_WOWS_PREMIUM_EXP_FACTOR = 25
CE_CAMO_APPLIED = 26
CE_SIGNALS_APPLIED = 27
CE_BOOST_APPLIED = 28
CE_SERVE_APPLIED = 29
CE_AOGAS_FACTOR = 30
CE_AOGAS_ONLINE = 31

# playersPublicInfo (550)
PUB_TEAM = 6
PUB_RAW_EXP = 415
PUB_EXP = 416
PUB_DAMAGE = 438
PUB_INTERACTIONS = 417
PUB_PLANES_BY_SHIP = 292
PUB_PLANES_BY_PLANE = 293
PUB_SHIPS_KILLED = 32

COMMON_WINNER_TEAM = 3
COMMON_START_TIME = 2
COMMON_DURATION = 8

# subtotal_economics[6]
SUB_ELITE = 0
SUB_FREE = 1
SUB_SHIP = 2
SUB_CREDITS = 3
SUB_CREW = 4
SUB_ACC = 5
SUB_NAMES = {
    SUB_ELITE: "elite_exp",
    SUB_FREE: "free_exp",
    SUB_SHIP: "ship_exp",
    SUB_CREDITS: "credits",
    SUB_CREW: "crew_exp",
    SUB_ACC: "acc_level",
}
SUB_DISPLAY_NAME = {
    SUB_CREDITS: "银币",
    SUB_SHIP: "战舰经验",
    SUB_FREE: "全局经验",
    SUB_CREW: "指挥官经验",
    SUB_ELITE: "精英指挥官经验",
    SUB_ACC: "账号等级",
}

# 客户端本地化（bin/13533442/res/texts/zh_cn/LC_MESSAGES/global.mo）里的行文案
LABELS = {
    "without_prem": "无高级账号",              # IDS_WITHOUT_PREM
    "with_prem_wg": "有Wargaming高级账号",     # IDS_WITH_PREM
    "with_prem_wows": "有战舰高级账号",        # IDS_WITH_PREM_WOWS
    "taken_till_battle": "战斗所得",           # IDS_BATTLE_STATS_TAKEN_TILL_BATTLE
    "credited": "获得",                        # IDS_BATTLE_STATS_IS_CREDITED
    "modifiers": "加成",                       # IDS_MODIFIERS
    "spent": "已花费",                         # IDS_SPENT_PER_BATTLE
    "total": "总共：",                          # IDS_BATTLE_STATS_TOTAL
    "repair": "修理",                          # IDS_AUTO_SERVICE
    "ammo": "弹药补充",                        # IDS_BATTLE_STATS_REAMMUNITION
    "camo": "涂装",                            # IDS_CAMOUFLAGE
    "signals": "信号旗",                       # IDS_SIGNALS
    "boost": "收益加成",                       # IDS_ECONOMIC_BOOSTS_TTX_LABEL
    "clan": "军团奖励",                        # IDS_CLAN_SUPPLY_BONUS
    "first_win": "每日获胜奖励",               # IDS_FIRST_WIN
    "battle_bonus": "胜利加成",                # IDS_BATTLE_BONUS（未在截图局出现）
}

# 截图局（economy_full.png / personal_full.png / team_full.png）的 UI 数字
SCREENSHOT_BATTLE = "20261116_235536_PBSB110-Conqueror_46_Estuary"
SCREENSHOT = {
    "credits": {
        "no_prem": {"earned": 155242, "bonus": 62097, "spent": 181500, "net": 35839},
        "wows_prem": {"earned": 232863, "bonus": 93146, "spent": 181500, "net": 144509},
    },
    "ship_exp": {
        "no_prem": {"earned": 830, "bonus": 872, "net": 1702},
        "wows_prem": {"earned": 1370, "bonus": 1439, "net": 2809},
    },
    "free_exp": {"no_prem": 623, "wows_prem": 1028},
    "crew_exp": {
        "no_prem": {"earned": 830, "bonus": 1785, "net": 2615},
        "wows_prem": {"earned": 1370, "bonus": 2946, "net": 4316},
    },
    "elite_exp": {"no_prem": 131, "wows_prem": 216},
    "personal": {"credits": 326009, "ship_exp": 2809, "free_exp": 1028},
    "rows": {
        # 截图里实际出现的明细行（百分比 / 金额）
        "credits_mod": {"pct": 0.4, "no_prem": 62097, "wows_prem": 93146},
        "ship_mod": {"pct": 1.0, "no_prem": 830, "wows_prem": 1370},
        "ship_clan": {"pct": 0.05, "no_prem": 42, "wows_prem": 69},
    },
}


def load(path: Path):
    with path.open("r", encoding="utf-8") as f:
        return json.load(f)


def ceil(x: float) -> int:
    """UI 的向上取整；减 1e-9 抵消二进制浮点误差（如 68.49999999999999）。"""
    return math.ceil(x - 1e-9)


def enabled(entry) -> bool:
    return len(entry) < 3 or bool(entry[2])


def pct_sum(items) -> float:
    return sum(float(e[1]) for e in items if enabled(e))


def entry_list(sub_item: dict, kind: str):
    out = []
    for e in sub_item.get(kind) or []:
        if enabled(e):
            out.append(e)
    return out


def fmt_pct(p: float) -> str:
    v = p * 100.0
    if abs(v - round(v)) < 1e-9:
        return f"{int(round(v))}%"
    return f"{v:.2f}%"


def row_label(kind: str, raw, pct: float, currency: str) -> str:
    if kind == "mod":
        # mod 只有数字 id，客户端按币种显示 "+N% <币种>"
        return f"+{fmt_pct(pct)} {currency}"
    name = str(raw)
    if name == "CLAN_SUPPLY_BONUS":
        return LABELS["clan"]
    if name == "FIRST_WIN":
        return LABELS["first_win"]
    return name


def collect_rows(sub_item: dict, currency: str):
    """把 subtotal 的 mod/base/sse 规范成 UI 行：先 mod 后 base（截图顺序），sse 追加在后。"""
    rows = []
    for kind in ("mod", "base", "sse"):
        for e in entry_list(sub_item, kind):
            p = float(e[1])
            rows.append(
                {
                    "kind": kind,
                    "id": str(e[0]),
                    "pct": p,
                    "label": row_label(kind, e[0], p, currency),
                }
            )
    return rows


def compute_column(base_value: float, factor: float, rows):
    """一列（无高账 / 有战舰高账）：
    earned = ceil(base * factor)
    每条明细 = ceil(earned * pct)
    加成 = 明细之和
    """
    earned = ceil(base_value * factor)
    out_rows = []
    for r in rows:
        amt = ceil(earned * r["pct"])
        out_rows.append({**r, "amount": amt})
    bonus = sum(r["amount"] for r in out_rows)
    return {
        "factor": factor,
        "earned": earned,
        "rows": out_rows,
        "bonus_pct": sum(r["pct"] for r in rows),
        "bonus": bonus,
        "pre_spend": earned + bonus,
    }


def compute_battle(dump_path: Path):
    d = load(dump_path)
    meta_path = dump_path.with_name(dump_path.stem + ".meta.json")
    meta = load(meta_path) if meta_path.exists() else {}
    pd = d["privateDataList"]
    ce = pd[PD_COMMON]
    se = pd[PD_SUBTOTAL]
    init = pd[PD_INIT]
    acc = d["accountDBID"]
    ppi = d["playersPublicInfo"]
    me = ppi[str(acc)] if isinstance(ppi, dict) else ppi[acc]
    winner = d["commonList"][COMMON_WINNER_TEAM]
    team = me[PUB_TEAM]
    win = team == winner

    credits_base = init[0] - init[1] + init[4]
    exp_base = init[3] - init[2]

    credits_rows = collect_rows(se[SUB_CREDITS], SUB_DISPLAY_NAME[SUB_CREDITS])
    ship_rows = collect_rows(se[SUB_SHIP], SUB_DISPLAY_NAME[SUB_SHIP])
    free_rows = collect_rows(se[SUB_FREE], SUB_DISPLAY_NAME[SUB_FREE])
    crew_rows = collect_rows(se[SUB_CREW], SUB_DISPLAY_NAME[SUB_CREW])

    f_cred = [1.0, float(ce[CE_WOWS_PREMIUM_CREDITS_FACTOR])]
    f_exp = [1.0, float(ce[CE_WOWS_PREMIUM_EXP_FACTOR])]
    col_keys = ["no_prem", "wows_prem"]

    credits = {k: compute_column(credits_base, f, credits_rows) for k, f in zip(col_keys, f_cred)}
    ship = {k: compute_column(exp_base, f, ship_rows) for k, f in zip(col_keys, f_exp)}
    crew = {k: compute_column(exp_base, f, crew_rows) for k, f in zip(col_keys, f_exp)}

    free_pct = pct_sum(entry_list(se[SUB_FREE], "mod") + entry_list(se[SUB_FREE], "base") + entry_list(se[SUB_FREE], "sse"))
    free = {
        k: ceil(ship[k]["earned"] * float(ce[CE_FREE_EXP_FACTOR]) * (1.0 + free_pct))
        for k in col_keys
    }
    elite = {k: ceil(crew[k]["pre_spend"] * 0.05) for k in col_keys}

    repair = ce[CE_REPAIR_CREDITS]
    repair_factor = ce[CE_REPAIR_FACTOR]
    repair_list = ce[CE_REPAIR_LIST]
    repair_discount = pct_sum(repair_list)
    repair_full = (repair / repair_factor) if repair_factor else 0.0
    ammo = ce[CE_LOAD_CREDITS]
    ammo_list = ce[CE_LOAD_LIST]
    camo = ce[CE_CAMO_CREDITS]
    signals = ce[CE_SIGNALS_CREDITS]
    boost = ce[CE_BOOST_CREDITS]
    spent = repair + ammo + camo + signals + boost

    for k in col_keys:
        credits[k]["net"] = credits[k]["pre_spend"] - spent

    first_win = any("FIRST_WIN" in [str(e[0]) for e in entry_list(se[i], "base")] for i in range(6))
    mod_counts = {SUB_NAMES[i]: len(entry_list(se[i], "mod")) for i in range(6)}
    base_counts = {SUB_NAMES[i]: len(entry_list(se[i], "base")) for i in range(6)}

    # 计算顺序歧义：V2 = 明细直接用「未取整的获得」算（V1 为本脚本口径）
    order_delta = {}
    for cat, base_value, rows, factors in (
        ("credits", credits_base, credits_rows, f_cred),
        ("ship_exp", exp_base, ship_rows, f_exp),
        ("crew_exp", exp_base, crew_rows, f_exp),
    ):
        for key, f in zip(col_keys, factors):
            unrounded = base_value * f
            v1 = [ceil(ceil(base_value * f) * r["pct"]) for r in rows]
            v2 = [ceil(unrounded * r["pct"]) for r in rows]
            plus = sum(v1)
            order_delta[f"{cat}.{key}"] = {
                "v1_bonus": plus,
                "v2_bonus": sum(v2),
                "delta": plus - sum(v2),
            }

    # 逐行 ceil 与「先加总百分比再 ceil」的歧义
    agg = {}
    for cat, base_value, rows, factors in (
        ("credits", credits_base, credits_rows, f_cred),
        ("ship_exp", exp_base, ship_rows, f_exp),
        ("crew_exp", exp_base, crew_rows, f_exp),
    ):
        for key, f in zip(col_keys, factors):
            earned = ceil(base_value * f)
            per_row = sum(ceil(earned * r["pct"]) for r in rows)
            one_ceil = ceil(earned * sum(r["pct"] for r in rows))
            agg[f"{cat}.{key}"] = {"per_row": per_row, "one_ceil": one_ceil, "delta": per_row - one_ceil}

    return {
        "file": dump_path.name,
        "meta": {
            "map": meta.get("mapDisplayName"),
            "game_type": meta.get("gameType"),
            "match_group": meta.get("matchGroup"),
            "date_time": meta.get("dateTime"),
        },
        "premium_type": pd[PD_PREMIUM_TYPE],
        "win": win,
        "team_id": team,
        "winner_team_id": winner,
        "first_win": first_win,
        "init": {
            "credits": init[0],
            "credits_penalty": init[1],
            "exp_penalty": init[2],
            "exp": init[3],
            "credits_compensation": init[4],
        },
        "credits_base": credits_base,
        "exp_base": exp_base,
        "common": {
            "repair_credits": repair,
            "repair_factor": repair_factor,
            "repair_full": repair_full,
            "repair_discount_pct": repair_discount,
            "repair_list": repair_list,
            "ammo_credits": ammo,
            "ammo_list": ammo_list,
            "ammo_shots": sum(int(x[0]) for x in ammo_list),
            "camo_credits": camo,
            "camo_gold": ce[CE_CAMO_GOLD],
            "camo_list": ce[CE_CAMO_LIST],
            "signals_credits": signals,
            "signals_list": ce[CE_SIGNALS_LIST],
            "boost_credits": boost,
            "boost_gold": ce[CE_BOOST_GOLD],
            "boost_list": ce[CE_BOOST_LIST],
            "deficit_list": ce[CE_DEFICIT_LIST],
            "spent": spent,
            "free_exp_factor": ce[CE_FREE_EXP_FACTOR],
            "premium_credits_factor": ce[CE_PREMIUM_CREDITS_FACTOR],
            "premium_exp_factor": ce[CE_PREMIUM_EXP_FACTOR],
            "wows_premium_credits_factor": ce[CE_WOWS_PREMIUM_CREDITS_FACTOR],
            "wows_premium_exp_factor": ce[CE_WOWS_PREMIUM_EXP_FACTOR],
            "enabled": {
                "ship_service": ce[CE_SHIP_SERVICE_ENABLED],
                "credits": ce[CE_CREDITS_ENABLED],
                "exp": ce[CE_EXP_ENABLED],
                "crew_exp": ce[CE_CREW_EXP_ENABLED],
                "free_exp": ce[CE_FREE_EXP_ENABLED],
                "acc": ce[CE_ACC_ENABLED],
                "clan_supply": ce[CE_CLAN_ENABLED],
            },
            "aogas_factor": ce[CE_AOGAS_FACTOR],
        },
        "bonus_entries": {
            "credits": credits_rows,
            "ship_exp": ship_rows,
            "free_exp": free_rows,
            "crew_exp": crew_rows,
        },
        "computed": {
            "no_prem": {
                "credits": credits["no_prem"],
                "ship_exp": ship["no_prem"],
                "free_exp": free["no_prem"],
                "crew_exp": crew["no_prem"],
                "elite_exp": elite["no_prem"],
            },
            "wows_prem": {
                "credits": credits["wows_prem"],
                "ship_exp": ship["wows_prem"],
                "free_exp": free["wows_prem"],
                "crew_exp": crew["wows_prem"],
                "elite_exp": elite["wows_prem"],
            },
        },
        "personal_summary": {
            "credits": credits["wows_prem"]["pre_spend"],
            "ship_exp": ship["wows_prem"]["pre_spend"],
            "free_exp": free["wows_prem"],
        },
        "counts": {"mod": mod_counts, "base": base_counts},
        "raw_subtotal": se,
        "order_variants": order_delta,
        "aggregate_variants": agg,
        "public": {
            "team_id": team,
            "raw_exp": me[PUB_RAW_EXP],
            "exp": me[PUB_EXP],
            "damage": me[PUB_DAMAGE],
            "ships_killed": me[PUB_SHIPS_KILLED],
            "planes_killed": me[PUB_PLANES_BY_SHIP] + me[PUB_PLANES_BY_PLANE],
        },
    }


def check_screenshot(battles):
    target = next(b for b in battles if b["file"].startswith(SCREENSHOT_BATTLE))
    c = target["computed"]
    checks = []

    def add(name, actual, expected):
        checks.append({"name": name, "actual": actual, "expected": expected, "pass": actual == expected})

    low = c["no_prem"]
    high = c["wows_prem"]
    add("credits.no_prem.earned", low["credits"]["earned"], SCREENSHOT["credits"]["no_prem"]["earned"])
    add("credits.no_prem.bonus", low["credits"]["bonus"], SCREENSHOT["credits"]["no_prem"]["bonus"])
    add("credits.no_prem.net", low["credits"]["net"], SCREENSHOT["credits"]["no_prem"]["net"])
    add("credits.wows_prem.earned", high["credits"]["earned"], SCREENSHOT["credits"]["wows_prem"]["earned"])
    add("credits.wows_prem.bonus", high["credits"]["bonus"], SCREENSHOT["credits"]["wows_prem"]["bonus"])
    add("credits.wows_prem.net", high["credits"]["net"], SCREENSHOT["credits"]["wows_prem"]["net"])
    add("spent", target["common"]["spent"], 181500)
    add("repair", target["common"]["repair_credits"], 127500)
    add("repair_full", int(round(target["common"]["repair_full"])), 150000)
    add("repair_discount_pct", round(target["common"]["repair_discount_pct"], 6), -0.15)
    add("ammo", target["common"]["ammo_credits"], 54000)
    add("ship.no_prem.earned", low["ship_exp"]["earned"], SCREENSHOT["ship_exp"]["no_prem"]["earned"])
    add("ship.no_prem.bonus", low["ship_exp"]["bonus"], SCREENSHOT["ship_exp"]["no_prem"]["bonus"])
    add("ship.no_prem.net", low["ship_exp"]["pre_spend"], SCREENSHOT["ship_exp"]["no_prem"]["net"])
    add("ship.wows_prem.earned", high["ship_exp"]["earned"], SCREENSHOT["ship_exp"]["wows_prem"]["earned"])
    add("ship.wows_prem.bonus", high["ship_exp"]["bonus"], SCREENSHOT["ship_exp"]["wows_prem"]["bonus"])
    add("ship.wows_prem.net", high["ship_exp"]["pre_spend"], SCREENSHOT["ship_exp"]["wows_prem"]["net"])
    add("free.no_prem", low["free_exp"], SCREENSHOT["free_exp"]["no_prem"])
    add("free.wows_prem", high["free_exp"], SCREENSHOT["free_exp"]["wows_prem"])
    add("crew.no_prem.earned", low["crew_exp"]["earned"], SCREENSHOT["crew_exp"]["no_prem"]["earned"])
    add("crew.no_prem.bonus", low["crew_exp"]["bonus"], SCREENSHOT["crew_exp"]["no_prem"]["bonus"])
    add("crew.no_prem.net", low["crew_exp"]["pre_spend"], SCREENSHOT["crew_exp"]["no_prem"]["net"])
    add("crew.wows_prem.earned", high["crew_exp"]["earned"], SCREENSHOT["crew_exp"]["wows_prem"]["earned"])
    add("crew.wows_prem.bonus", high["crew_exp"]["bonus"], SCREENSHOT["crew_exp"]["wows_prem"]["bonus"])
    add("crew.wows_prem.net", high["crew_exp"]["pre_spend"], SCREENSHOT["crew_exp"]["wows_prem"]["net"])
    add("elite.no_prem", low["elite_exp"], SCREENSHOT["elite_exp"]["no_prem"])
    add("elite.wows_prem", high["elite_exp"], SCREENSHOT["elite_exp"]["wows_prem"])
    add("personal.credits", target["personal_summary"]["credits"], SCREENSHOT["personal"]["credits"])
    add("personal.ship_exp", target["personal_summary"]["ship_exp"], SCREENSHOT["personal"]["ship_exp"])
    add("personal.free_exp", target["personal_summary"]["free_exp"], SCREENSHOT["personal"]["free_exp"])

    rows = {}
    # 明细行金额：截图里的三条明细（mod 40% 银币 / mod 100% 战舰经验 / base 军团 5%）
    for key, cat, kind, target_pct in (
        ("credits_mod", "credits", "mod", 0.4),
        ("ship_mod", "ship_exp", "mod", 1.0),
        ("ship_clan", "ship_exp", "base", 0.05),
    ):
        row_no = next(r for r in low[cat]["rows"] if r["kind"] == kind and abs(r["pct"] - target_pct) < 1e-9)
        row_pr = next(r for r in high[cat]["rows"] if r["kind"] == kind and abs(r["pct"] - target_pct) < 1e-9)
        rows[key] = {"pct": target_pct, "no_prem": row_no["amount"], "wows_prem": row_pr["amount"]}
        add(f"row.{key}.no_prem", row_no["amount"], SCREENSHOT["rows"][key]["no_prem"])
        add(f"row.{key}.wows_prem", row_pr["amount"], SCREENSHOT["rows"][key]["wows_prem"])

    return target, checks, rows


def main():
    dump_dir = Path(sys.argv[1]) if len(sys.argv) > 1 else DUMP_DIR
    files = sorted(p for p in dump_dir.glob("*.json") if not p.name.endswith(".meta.json"))
    if not files:
        print(f"no dumps in {dump_dir}", file=sys.stderr)
        return 2
    battles = [compute_battle(p) for p in files]
    print(f"loaded {len(battles)} battles")

    # ---- 截图局 ----
    target, checks, rows = check_screenshot(battles)
    failed = [c for c in checks if not c["pass"]]
    print(f"screenshot checks: {len(checks) - len(failed)}/{len(checks)} pass")
    for c in failed:
        print("  FAIL", c)

    # ---- 30 局统计 ----
    stats = {
        "battles": len(battles),
        "wins": sum(b["win"] for b in battles),
        "first_win": sum(b["first_win"] for b in battles),
        "event_battles": sum(1 for b in battles if b["meta"]["game_type"] == "EventBattle"),
        "premium_type": {},
        "negative_net_no_prem": [],
        "zero_spend": [],
        "no_mod": {},
        "no_base": {},
        "penalties_nonzero": 0,
        "compensation_nonzero": 0,
        "deficit_nonempty": 0,
        "sse_nonempty": 0,
        "camo_cost": 0,
        "signals_cost": 0,
        "boost_cost": 0,
        "gold_cost": 0,
        "disabled_flags": 0,
    }
    for b in battles:
        stats["premium_type"][str(b["premium_type"])] = stats["premium_type"].get(str(b["premium_type"]), 0) + 1
        if b["computed"]["no_prem"]["credits"]["net"] < 0:
            stats["negative_net_no_prem"].append(b["file"])
        if b["common"]["spent"] == 0:
            stats["zero_spend"].append(b["file"])
        for cat, n in b["counts"]["mod"].items():
            if n == 0:
                stats["no_mod"].setdefault(cat, 0)
                stats["no_mod"][cat] += 1
        for cat, n in b["counts"]["base"].items():
            if n == 0:
                stats["no_base"].setdefault(cat, 0)
                stats["no_base"][cat] += 1
        if b["init"]["credits_penalty"] or b["init"]["exp_penalty"]:
            stats["penalties_nonzero"] += 1
        if b["init"]["credits_compensation"]:
            stats["compensation_nonzero"] += 1
        if b["common"]["deficit_list"]:
            stats["deficit_nonempty"] += 1
        if any(item.get("sse") for item in b["raw_subtotal"]):
            stats["sse_nonempty"] += 1
        if b["common"]["camo_credits"] or b["common"]["camo_gold"]:
            stats["camo_cost"] += 1
        if b["common"]["signals_credits"]:
            stats["signals_cost"] += 1
        if b["common"]["boost_credits"] or b["common"]["boost_gold"]:
            stats["boost_cost"] += 1
        if b["common"]["camo_gold"] or b["common"]["boost_gold"]:
            stats["gold_cost"] += 1
        if not all(b["common"]["enabled"].values()):
            stats["disabled_flags"] += 1

    # exp vs raw_exp（30 局 × 全部玩家）
    exp_stats = {"players": 0, "winners": 0, "losers": 0, "loser_mismatch": 0,
                 "winner_delta": {}, "winner_abs_gt1": 0}
    for p in files:
        d = load(p)
        winner = d["commonList"][COMMON_WINNER_TEAM]
        for arr in d["playersPublicInfo"].values():
            exp_stats["players"] += 1
            raw, exp, team = arr[PUB_RAW_EXP], arr[PUB_EXP], arr[PUB_TEAM]
            if team == winner:
                exp_stats["winners"] += 1
                delta = exp - 1.5 * raw
                key = f"{delta:.1f}"
                exp_stats["winner_delta"][key] = exp_stats["winner_delta"].get(key, 0) + 1
                if abs(delta) > 1:
                    exp_stats["winner_abs_gt1"] += 1
            else:
                exp_stats["losers"] += 1
                if exp != raw:
                    exp_stats["loser_mismatch"] += 1

    # 取整反例统计
    variants = {"order_diff": 0, "order_diff_battles": [], "aggregate_diff": 0,
                "aggregate_diff_battles": [], "fractional_rows": 0}
    for b in battles:
        for k, v in b["order_variants"].items():
            if v["delta"]:
                variants["order_diff"] += 1
                variants["order_diff_battles"].append(f"{b['file']}:{k}:{v['delta']}")
        for k, v in b["aggregate_variants"].items():
            if v["delta"]:
                variants["aggregate_diff"] += 1
                variants["aggregate_diff_battles"].append(f"{b['file']}:{k}:{v['delta']}")
        for key in ("no_prem", "wows_prem"):
            for cat in ("credits", "ship_exp", "crew_exp"):
                for r in b["computed"][key][cat]["rows"]:
                    x = b["computed"][key][cat]["earned"] * r["pct"]
                    if abs(x - round(x)) > 1e-9:
                        variants["fractional_rows"] += 1
    print("stats:", json.dumps(stats, ensure_ascii=False))
    print("exp_stats:", json.dumps(exp_stats, ensure_ascii=False))
    print("variants:", json.dumps(variants, ensure_ascii=False))

    # ---- per-battle.csv ----
    csv_path = HERE / "per-battle.csv"
    fieldnames = [
        "file", "map", "game_type", "date_time", "premium_type", "winner_team_id", "own_team", "win",
        "first_win", "event_battle",
        "init_credits", "init_credits_penalty", "init_exp_penalty", "init_exp", "init_credits_compensation",
        "credits_base", "exp_base",
        "credits_mod_pct", "credits_base_pct", "ship_mod_pct", "ship_base_pct",
        "free_mod_pct", "free_base_pct", "crew_mod_pct", "crew_base_pct",
        "free_exp_factor", "premium_credits_factor", "premium_exp_factor",
        "wows_premium_credits_factor", "wows_premium_exp_factor",
        "repair_credits", "repair_factor", "repair_full", "repair_discount_pct", "repair_discount_ids",
        "ammo_credits", "ammo_shots", "camo_credits", "signals_credits", "boost_credits", "spent_total",
        "deficit_list_len", "camo_gold", "boost_gold", "aogas_factor",
        "no_prem_credits_earned", "no_prem_credits_bonus", "no_prem_credits_net",
        "prem_credits_earned", "prem_credits_bonus", "prem_credits_net",
        "no_prem_ship_earned", "no_prem_ship_bonus", "no_prem_ship_total",
        "prem_ship_earned", "prem_ship_bonus", "prem_ship_total",
        "no_prem_free_exp", "prem_free_exp",
        "no_prem_crew_earned", "no_prem_crew_bonus", "no_prem_crew_total", "no_prem_elite",
        "prem_crew_earned", "prem_crew_bonus", "prem_crew_total", "prem_elite",
        "personal_credits", "personal_ship_exp", "personal_free_exp",
        "public_raw_exp", "public_exp", "exp_minus_1_5raw",
        "order_variant_max_delta", "aggregate_variant_max_delta",
        "internal_check_ok", "screenshot_battle", "screenshot_err_max",
        "init_economics_json", "subtotal_base_json", "subtotal_mod_json", "subtotal_sse_json",
        "repair_list_json", "auto_load_list_json", "deficit_list_json",
    ]
    with csv_path.open("w", encoding="utf-8-sig", newline="") as f:
        w = csv.DictWriter(f, fieldnames=fieldnames)
        w.writeheader()
        for b in battles:
            c = b["computed"]
            low, high = c["no_prem"], c["wows_prem"]
            order_max = max(abs(v["delta"]) for v in b["order_variants"].values())
            agg_max = max(abs(v["delta"]) for v in b["aggregate_variants"].values())
            internal_ok = (
                low["credits"]["bonus"] == sum(r["amount"] for r in low["credits"]["rows"])
                and high["credits"]["net"] == high["credits"]["pre_spend"] - b["common"]["spent"]
                and low["ship_exp"]["pre_spend"] == low["ship_exp"]["earned"] + low["ship_exp"]["bonus"]
            )
            hit = b["file"].startswith(SCREENSHOT_BATTLE)
            err = ""
            if hit:
                err = max(abs(ck["actual"] - ck["expected"]) for ck in checks)
            w.writerow({
                "file": b["file"],
                "map": b["meta"]["map"],
                "game_type": b["meta"]["game_type"],
                "date_time": b["meta"]["date_time"],
                "premium_type": b["premium_type"],
                "winner_team_id": b["winner_team_id"],
                "own_team": b["team_id"],
                "win": int(b["win"]),
                "first_win": int(b["first_win"]),
                "event_battle": int(b["meta"]["game_type"] == "EventBattle"),
                "init_credits": b["init"]["credits"],
                "init_credits_penalty": b["init"]["credits_penalty"],
                "init_exp_penalty": b["init"]["exp_penalty"],
                "init_exp": b["init"]["exp"],
                "init_credits_compensation": b["init"]["credits_compensation"],
                "credits_base": b["credits_base"],
                "exp_base": b["exp_base"],
                "credits_mod_pct": sum(r["pct"] for r in b["bonus_entries"]["credits"] if r["kind"] == "mod"),
                "credits_base_pct": sum(r["pct"] for r in b["bonus_entries"]["credits"] if r["kind"] == "base"),
                "ship_mod_pct": sum(r["pct"] for r in b["bonus_entries"]["ship_exp"] if r["kind"] == "mod"),
                "ship_base_pct": sum(r["pct"] for r in b["bonus_entries"]["ship_exp"] if r["kind"] == "base"),
                "free_mod_pct": sum(r["pct"] for r in b["bonus_entries"]["free_exp"] if r["kind"] == "mod"),
                "free_base_pct": sum(r["pct"] for r in b["bonus_entries"]["free_exp"] if r["kind"] == "base"),
                "crew_mod_pct": sum(r["pct"] for r in b["bonus_entries"]["crew_exp"] if r["kind"] == "mod"),
                "crew_base_pct": sum(r["pct"] for r in b["bonus_entries"]["crew_exp"] if r["kind"] == "base"),
                "free_exp_factor": b["common"]["free_exp_factor"],
                "premium_credits_factor": b["common"]["premium_credits_factor"],
                "premium_exp_factor": b["common"]["premium_exp_factor"],
                "wows_premium_credits_factor": b["common"]["wows_premium_credits_factor"],
                "wows_premium_exp_factor": b["common"]["wows_premium_exp_factor"],
                "repair_credits": b["common"]["repair_credits"],
                "repair_factor": b["common"]["repair_factor"],
                "repair_full": round(b["common"]["repair_full"], 3),
                "repair_discount_pct": round(b["common"]["repair_discount_pct"], 6),
                "repair_discount_ids": "|".join(str(e[0]) for e in b["common"]["repair_list"] if enabled(e) and float(e[1])),
                "ammo_credits": b["common"]["ammo_credits"],
                "ammo_shots": b["common"]["ammo_shots"],
                "camo_credits": b["common"]["camo_credits"],
                "signals_credits": b["common"]["signals_credits"],
                "boost_credits": b["common"]["boost_credits"],
                "spent_total": b["common"]["spent"],
                "deficit_list_len": len(b["common"]["deficit_list"]),
                "camo_gold": b["common"]["camo_gold"],
                "boost_gold": b["common"]["boost_gold"],
                "aogas_factor": b["common"]["aogas_factor"],
                "no_prem_credits_earned": low["credits"]["earned"],
                "no_prem_credits_bonus": low["credits"]["bonus"],
                "no_prem_credits_net": low["credits"]["net"],
                "prem_credits_earned": high["credits"]["earned"],
                "prem_credits_bonus": high["credits"]["bonus"],
                "prem_credits_net": high["credits"]["net"],
                "no_prem_ship_earned": low["ship_exp"]["earned"],
                "no_prem_ship_bonus": low["ship_exp"]["bonus"],
                "no_prem_ship_total": low["ship_exp"]["pre_spend"],
                "prem_ship_earned": high["ship_exp"]["earned"],
                "prem_ship_bonus": high["ship_exp"]["bonus"],
                "prem_ship_total": high["ship_exp"]["pre_spend"],
                "no_prem_free_exp": low["free_exp"],
                "prem_free_exp": high["free_exp"],
                "no_prem_crew_earned": low["crew_exp"]["earned"],
                "no_prem_crew_bonus": low["crew_exp"]["bonus"],
                "no_prem_crew_total": low["crew_exp"]["pre_spend"],
                "no_prem_elite": low["elite_exp"],
                "prem_crew_earned": high["crew_exp"]["earned"],
                "prem_crew_bonus": high["crew_exp"]["bonus"],
                "prem_crew_total": high["crew_exp"]["pre_spend"],
                "prem_elite": high["elite_exp"],
                "personal_credits": b["personal_summary"]["credits"],
                "personal_ship_exp": b["personal_summary"]["ship_exp"],
                "personal_free_exp": b["personal_summary"]["free_exp"],
                "public_raw_exp": b["public"]["raw_exp"],
                "public_exp": b["public"]["exp"],
                "exp_minus_1_5raw": round(b["public"]["exp"] - 1.5 * b["public"]["raw_exp"], 3),
                "order_variant_max_delta": order_max,
                "aggregate_variant_max_delta": agg_max,
                "internal_check_ok": int(internal_ok),
                "screenshot_battle": int(hit),
                "screenshot_err_max": err,
                "init_economics_json": json.dumps(b["init"], ensure_ascii=False, separators=(",", ":")),
                "subtotal_base_json": json.dumps({SUB_NAMES[i]: se_i.get("base", []) for i, se_i in enumerate(b["raw_subtotal"])}, ensure_ascii=False, separators=(",", ":")),
                "subtotal_mod_json": json.dumps({SUB_NAMES[i]: se_i.get("mod", []) for i, se_i in enumerate(b["raw_subtotal"])}, ensure_ascii=False, separators=(",", ":")),
                "subtotal_sse_json": json.dumps({SUB_NAMES[i]: se_i.get("sse", []) for i, se_i in enumerate(b["raw_subtotal"])}, ensure_ascii=False, separators=(",", ":")),
                "repair_list_json": json.dumps(b["common"]["repair_list"], ensure_ascii=False, separators=(",", ":")),
                "auto_load_list_json": json.dumps(b["common"]["ammo_list"], ensure_ascii=False, separators=(",", ":")),
                "deficit_list_json": json.dumps(b["common"]["deficit_list"], ensure_ascii=False, separators=(",", ":")),
            })
    print(f"wrote {csv_path}")

    # ---- formulas.json ----
    formula_doc = {
        "schema": "neoradar/economy-formula-fit/1",
        "generated_by": "analyze_economy.py",
        "inputs": {
            "dump_dir": str(dump_dir),
            "battles": len(battles),
            "screenshot_battle": target["file"],
            "ui_screenshot": "scratch-shots/economy_full.png, personal_full.png",
            "client_localization": "bin/13533442/res/texts/zh_cn/LC_MESSAGES/global.mo",
        },
        "constants": {
            "rounding": "ceil (UI 所有金额/经验行向上取整；见 rounding_analysis)",
            "elite_rate": 0.05,
            "columns": [
                {"key": "no_prem", "label": LABELS["without_prem"], "label_id": "IDS_WITHOUT_PREM",
                 "credits_factor": 1.0, "exp_factor": 1.0},
                {"key": "wows_prem", "label": LABELS["with_prem_wows"], "label_id": "IDS_WITH_PREM_WOWS",
                 "credits_factor_field": "common_economics[24] wows_premium_credits_factor",
                 "exp_factor_field": "common_economics[25] wows_premium_exp_factor"},
            ],
            "premium_type_observed": stats["premium_type"],
            "premium_type_hypothesis": {
                "0": "无高账：右列是否存在/显示哪一列未观测（本批无 0）",
                "1": "Wargaming 高级账号：客户端另有 IDS_WITH_PREM='有Wargaming高级账号' 列文案；推断右列改用 premium_credits_factor/premium_exp_factor（均 1.5）。本批无 1，未观测",
                "2": "战舰高级账号：右列 IDS_WITH_PREM_WOWS，用 wows_premium_*；本批 30/30 是 2，截图 exp 1370=830*1.65 证明 1.65，排除 premium_exp_factor(1.5→1245)",
            },
            "columns_are_not_fixed": "客户端同时存在 IDS_WITH_PREM(有Wargaming高级账号) 和 IDS_WITH_PREM_WOWS(有战舰高级账号) 两个右列标题；右列标题与系数随 premium_type 变化（type1/type2），不是永久固定的两列。type 0 下是否两列都显示未观测。",
            "indices": {
                "privateDataList": {"init_economics": PD_INIT, "common_economics": PD_COMMON,
                                    "subtotal_economics": PD_SUBTOTAL, "premium_type": PD_PREMIUM_TYPE},
                "common_economics": {
                    "auto_repair_list": CE_REPAIR_LIST, "auto_repair_credits": CE_REPAIR_CREDITS,
                    "auto_repair_factor": CE_REPAIR_FACTOR, "auto_load_list": CE_LOAD_LIST,
                    "auto_load_credits": CE_LOAD_CREDITS, "auto_camo_credits": CE_CAMO_CREDITS,
                    "auto_camo_gold": CE_CAMO_GOLD, "auto_camo_list": CE_CAMO_LIST,
                    "auto_signals_list": CE_SIGNALS_LIST, "auto_signals_credits": CE_SIGNALS_CREDITS,
                    "auto_boost_list": CE_BOOST_LIST, "auto_boost_credits": CE_BOOST_CREDITS,
                    "auto_boost_gold": CE_BOOST_GOLD, "deficit_list": CE_DEFICIT_LIST,
                    "free_exp_factor": CE_FREE_EXP_FACTOR,
                    "premium_credits_factor": CE_PREMIUM_CREDITS_FACTOR,
                    "premium_exp_factor": CE_PREMIUM_EXP_FACTOR,
                    "wows_premium_credits_factor": CE_WOWS_PREMIUM_CREDITS_FACTOR,
                    "wows_premium_exp_factor": CE_WOWS_PREMIUM_EXP_FACTOR,
                },
                "subtotal_economics": {SUB_NAMES[i]: i for i in range(6)},
                "playersPublicInfo": {"team_id": PUB_TEAM, "raw_exp": PUB_RAW_EXP, "exp": PUB_EXP,
                                      "damage": PUB_DAMAGE, "interactions": PUB_INTERACTIONS,
                                      "planes_killed_by_ship": PUB_PLANES_BY_SHIP,
                                      "planes_killed_by_plane": PUB_PLANES_BY_PLANE,
                                      "ships_killed": PUB_SHIPS_KILLED},
                "commonList": {"winner_team_id": COMMON_WINNER_TEAM, "start_time": COMMON_START_TIME,
                               "duration": COMMON_DURATION},
            },
            "labels": LABELS,
        },
        "formulas": {
            "credits_base": "init[0] - init[1] + init[4]  (penalty / compensation 本批恒 0)",
            "exp_base": "init[3] - init[2]  (exp_penalty 本批恒 0)",
            "column_earned": "ceil(base * factor)  # 经济页的『获得』；银币区它同时就是『战斗所得』行",
            "row_amount": "ceil(earned * pct)  # 每条 mod/base/sse 明细单独取整",
            "column_bonus": "sum(row_amount)  # 经济页『加成』行",
            "credits_pre_spend": "earned + bonus  # 个人页的『战斗所得』(=326009)，注意与经济页『战斗所得』行不同",
            "credits_net": "earned + bonus - (repair + ammo + camo + signals + boost)  # 经济页『总共』",
            "ship_exp_total": "earned + bonus  (subtotal[2])",
            "free_exp": "ceil(ship_earned * free_exp_factor * (1 + sum(subtotal[1] mod/base/sse pct)))",
            "crew_exp_total": "earned + bonus  (subtotal[4])",
            "elite_exp": "ceil(crew_exp_total * 0.05)",
            "personal_summary": "premium_type==2 时取 wows_prem 列：credits_pre_spend / ship_exp_total / free_exp",
            "team_page": "playersPublicInfo[i][416] (exp)；胜方 = 1.5 * raw_exp ± 1（服务器取整误差）",
        },
        "rounding_analysis": {
            "rule": "ceil",
            "screenshot_counterexamples": [
                {"expr": "155242 * 0.4 = 62096.8", "ui": 62097, "excludes": "floor"},
                {"expr": "232863 * 0.4 = 93145.2", "ui": 93146, "excludes": "floor, round"},
                {"expr": "1370 * 1.05 = 1438.5", "ui": 1439, "excludes": "banker's rounding (1438)"},
                {"expr": "2615 * 0.05 = 130.75", "ui": 131, "excludes": "floor"},
                {"expr": "830 * 0.1 * 7.5 = 622.5", "ui": 623, "excludes": "banker's rounding (622)"},
                {"expr": "830 * 3.15 = 2614.5", "ui": 2615, "excludes": "banker's rounding (2614)"},
            ],
            "order_variants": {
                "description": "V1=明细基于已取整的获得(ceil(base*factor))；V2=明细基于未取整 base*factor。截图局指挥官加成 2946 排除 V2(2945)，故 V1 成立。30 局里 V1/V2 共 22 处不同：Pobeda 的 +800% 战舰经验最多差 7，指挥官 +215% 普遍差 1。",
                "verdict": "V1 (先 ceil 获得，再按整数获得算每条明细)",
                "diff_count": variants["order_diff"],
                "diffs": variants["order_diff_battles"],
            },
            "aggregate_variants": {
                "description": "per_row=逐行 ceil 再求和；one_ceil=先加总百分比再 ceil。截图局两者同值；30 局中 5 处不同（1 处战舰经验、4 处指挥官），最大差 1。采用 per_row（截图里加成=各行金额之和，逐行求和保证面板自洽）。",
                "verdict": "per_row (逐行 ceil 后求和)",
                "diff_count": variants["aggregate_diff"],
                "diffs": variants["aggregate_diff_battles"],
            },
            "fractional_row_count": variants["fractional_rows"],
        },
        "screenshot_checks": {
            "battle": target["file"],
            "checks": checks,
            "rows": rows,
            "all_pass": not failed,
        },
        "team_page_check": {
            "rule": "按 exp 降序；列 = (exp[416], ships_killed[32], planes_killed_by_ship[292]+planes_killed_by_plane[293])",
            "our_team": [
                [830, 0, 2], [774, 1, 0], [736, 1, 0], [709, 0, 4], [673, 0, 0], [643, 1, 1],
                [640, 1, 5], [633, 0, 1], [604, 0, 0], [530, 0, 1], [527, 0, 0], [267, 0, 0],
            ],
            "enemy_team": [
                [2142, 3, 0], [1932, 1, 0], [1850, 1, 0], [1799, 2, 0], [1650, 1, 0], [1497, 0, 0],
                [1469, 0, 0], [1353, 2, 0], [1327, 1, 0], [1096, 1, 0], [1050, 0, 0], [887, 0, 0],
            ],
            "note": "与 team_full.png 的 24 行完全一致；证明队伍页用 exp 而不是 raw_exp，且击落列=292+293。",
        },
        "exp_vs_raw": exp_stats,
        "edge_stats": stats,
        "battles": [
            {
                "file": b["file"],
                "meta": b["meta"],
                "premium_type": b["premium_type"],
                "win": b["win"],
                "first_win": b["first_win"],
                "init": b["init"],
                "credits_base": b["credits_base"],
                "exp_base": b["exp_base"],
                "common": {
                    "repair_credits": b["common"]["repair_credits"],
                    "repair_factor": b["common"]["repair_factor"],
                    "repair_full": round(b["common"]["repair_full"], 6),
                    "repair_discount_pct": b["common"]["repair_discount_pct"],
                    "ammo_credits": b["common"]["ammo_credits"],
                    "camo_credits": b["common"]["camo_credits"],
                    "signals_credits": b["common"]["signals_credits"],
                    "boost_credits": b["common"]["boost_credits"],
                    "spent": b["common"]["spent"],
                    "free_exp_factor": b["common"]["free_exp_factor"],
                    "wows_premium_credits_factor": b["common"]["wows_premium_credits_factor"],
                    "wows_premium_exp_factor": b["common"]["wows_premium_exp_factor"],
                },
                "bonus_entries": {
                    k: [{"kind": r["kind"], "id": r["id"], "pct": r["pct"], "label": r["label"]} for r in v]
                    for k, v in b["bonus_entries"].items()
                },
                "computed": b["computed"],
                "personal_summary": b["personal_summary"],
                "public_exp_raw": {"exp": b["public"]["exp"], "raw_exp": b["public"]["raw_exp"]},
            }
            for b in battles
        ],
    }
    json_path = HERE / "formulas.json"
    with json_path.open("w", encoding="utf-8") as f:
        json.dump(formula_doc, f, ensure_ascii=False, indent=1)
    print(f"wrote {json_path}")
    return 0 if not failed else 1


if __name__ == "__main__":
    raise SystemExit(main())
