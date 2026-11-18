#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
逐数字复核详细信息/队伍成绩/个人成绩截图（20261116_235536 Conqueror 46_Estuary）。

用法：
  C:\\Users\\xyg\\.dsh\\dsh-runtimes\\dsh-primary-runtime\\dependencies\\python\\python.exe check_detailed.py

只读 dump/，打印 PASS/FAIL 表，并写 detailed-check.json。
"""
from __future__ import annotations

import json
import math
import struct
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
DUMP = HERE / "dump" / "20261116_235536_PBSB110-Conqueror_46_Estuary.json"

# playersPublicInfo 下标（docs/replay-demo-structure.md 3.3；与 replay_results.rs 一致）
TEAM, SHIP_ID = 6, 7
MAX_HP, REMAINED_HP, ALIVE = 15, 20, 21
LIFE_TIME, DISTANCE = 22, 23
SHIPS_KILLED = 32
SHOTS_MAIN_AP, SHOTS_MAIN_CS, SHOTS_MAIN_HE = 35, 36, 37
SHOTS_ATBA_AP, SHOTS_ATBA_CS, SHOTS_ATBA_HE = 38, 39, 40
SHOTS_DBOMB = 63
HITS_MAIN_AP, HITS_MAIN_CS, HITS_MAIN_HE = 68, 69, 70
HITS_ATBA_HE = 73
HITS_FIRE, HITS_FLOOD = 87, 88
HITS_DBOMB = 89
RECV_HITS_MAIN_AP, RECV_HITS_MAIN_CS, RECV_HITS_MAIN_HE = 104, 105, 106
RECV_HITS_ATBA_AP, RECV_HITS_ATBA_CS, RECV_HITS_ATBA_HE = 107, 108, 109
RECV_HITS_DBOMB = 128
RECV_HITS_ROCKET = 129
DMG_MAIN_AP, DMG_MAIN_CS, DMG_MAIN_HE = 160, 161, 162
DMG_ATBA_HE = 165
DMG_FIRE, DMG_FLOOD = 181, 182
DMG_DBOMB_DIRECT, DMG_DBOMB_SPLASH = 183, 184
DMG_DBOMB_AIRSUPPORT = 203
RECV_DMG_MAIN_AP, RECV_DMG_MAIN_CS, RECV_DMG_MAIN_HE = 206, 207, 208
RECV_DMG_TPD = (209, 210, 211)
RECV_DMG_BOMB = 212
RECV_DMG_TBOMB = 216
RECV_DMG_RAM = 220
RECV_DMG_ATBA_AP, RECV_DMG_ATBA_CS, RECV_DMG_ATBA_HE = 221, 222, 223
RECV_DMG_FIRE, RECV_DMG_FLOOD = 227, 228
RECV_DMG_EVENT = (229, 230, 231)
RECV_DMG_ROCKET = 238
RECV_DMG_ROCKET_AVIA = 239
RECV_DMG_DBOMB_AIRSUPPORT = 246
RECV_DMG_ADBOMB = 247
RECV_DMG_MISSILE = 248
MODULE_BREAKS = 272
RECV_BREAKS_ART, RECV_BREAKS_TPD, RECV_BREAKS_ATBA, RECV_BREAKS_AA, RECV_BREAKS_DC = 284, 285, 286, 287, 288
PLANES_BY_SHIP, PLANES_BY_PLANE = 292, 293
RAW_EXP, EXP = 415, 416
SCOUTING, INTERACTIONS = 424, 417
CP_CAPTURE, CP_DROPPED, TEAM_CAPTURE, TEAM_DROPPED = 426, 427, 432, 433
AGRO_ART, AGRO_TPD, AGRO_AIR, AGRO_DBOMB = 428, 429, 430, 431
DMG_AIRDEFENSE, DMG_PLANES_BY_PLANE = 434, 435
TOTAL_DAMAGE = 438
SHIPS_LOST, PLANES_LOST = 489, 490
FIRST_PLANES_SPOTTED_BY_SHIP, FIRST_PLANES_SPOTTED_BY_PLANE = 28, 29
VICTORY_POINTS = tuple(range(443, 478))

# 个人页勋带
RIBBON_MAIN_CALIBER = 493
RIBBON_PLANE = 496
RIBBON_BURN = 499
RIBBON_BASE_DEFENSE = 502
RIBBON_DETECTED = 512
RIBBON_ASSIST = 547

# 详细报告 interactions 的“舰船伤害”父字段（不含 _manual/_avia/_alt/_airsupport 子项，
# 不含 93 damage_adbomb——它与 65 damage_dbomb_airsupport 等值；30 局校验 30/30 等于 public[438]）
IT_DAMAGE_PARENTS = [
    49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 65, 66, 70, 71, 72, 73, 74, 75,
    76, 80, 84, 85, 86, 87, 88, 89, 90, 91, 92, 94,
]
IT_HITS_FIRE = 21
IT_FIRES = 96
IT_DMG_AIRDEFENSE = 235

# ------------------------------------------------------------------ 截图期望 --
EXPECT = {
    "top": {
        "total": 131688,
        "ships": [
            (37305, "菲菲公主的五星骑士", "BHG"),
            (29359, "梵影刀锋", "RY"),
            (28084, "好人是我000", "重庆舰队"),
            (26434, "暗影-铁血", "BHG"),
            (5745, "无法用星星表达我的意思", "HXJD"),
            (4761, "无畏级企业号12", "AABBC"),
        ],
    },
    "left": {
        "total_damage": 131688,
        "main_hits": 53, "main_damage": 91060, "main_shots": 180,
        "he_hits": 53, "he_damage": 91060,
        "ap_hits": 0, "ap_damage": 0,
        "other_damage": 40628, "fire_hits": 10, "fire_damage": 40628,
        "plane_damage": 3226,
    },
    "mid": {
        "ships_killed": 0, "ships_damaged": 6, "planes_killed": 2,
        "scouting_damage": 44563, "potential_damage": 2921050, "squadrons_spotted": 3,
        "capture": (0, 60), "defence": (8, 79), "victory_points": 0,
        "start": "23:56", "duration": 756.0, "life_time": 756.0, "distance_km": 39.78,
    },
    "right": {
        "total_damage": 132667,
        "gun_hits": 66, "gun_damage": 131734,
        "he_hits": 8, "he_damage": 8759,
        "ap_hits": 58, "ap_damage": 122975,
        "rocket_hits": 1, "rocket_damage": 933,
        "incaps": 1, "planes_lost": 0,
    },
    "personal": {
        "damage": 131688, "assist": 1, "burn": 10, "detected": 3,
        "main_caliber": 53, "plane": 2, "base_defense": 1,
    },
    "team_our": [
        (830, 0, 2), (774, 1, 0), (736, 1, 0), (709, 0, 4), (673, 0, 0), (643, 1, 1),
        (640, 1, 5), (633, 0, 1), (604, 0, 0), (530, 0, 1), (527, 0, 0), (267, 0, 0),
    ],
    "team_enemy": [
        (2142, 3, 0), (1932, 1, 0), (1850, 1, 0), (1799, 2, 0), (1650, 1, 0), (1497, 0, 0),
        (1469, 0, 0), (1353, 2, 0), (1327, 1, 0), (1096, 1, 0), (1050, 0, 0), (887, 0, 0),
    ],
}


def load(p: Path):
    with p.open("r", encoding="utf-8") as f:
        return json.load(f)


class Checker:
    def __init__(self):
        self.rows = []

    def check(self, page, name, actual, expected, rule):
        ok = actual == expected
        self.rows.append(
            {"page": page, "name": name, "expected": expected, "actual": actual, "rule": rule, "pass": ok}
        )
        return ok

    def check_ne(self, page, name, actual, expected, rule):
        """反例检查：错误公式应得到与截图不同的值。"""
        ok = actual != expected
        self.rows.append(
            {"page": page, "name": name, "expected": expected, "actual": actual, "rule": rule, "pass": ok}
        )
        return ok


def main():
    d = load(DUMP)
    me = d["playersPublicInfo"][str(d["accountDBID"])]
    it = me[INTERACTIONS]
    c = Checker()

    # ---------- 顶部 6 艘受伤敌舰轮播 ----------
    enemies = []
    for acc_id, arr in it.items():
        dmg = sum(arr[i] for i in IT_DAMAGE_PARENTS)
        p = d["playersPublicInfo"][acc_id]
        enemies.append((dmg, p[1], p[3], acc_id))
    enemies.sort(reverse=True)
    damaged = [e for e in enemies if e[0] > 0]
    c.check("top", "受伤敌舰数", len(damaged), 6, "interactions 父字段伤害 >0 的敌人数")
    c.check("top", "6 舰伤害合计", sum(e[0] for e in damaged), EXPECT["top"]["total"], "父字段伤害求和")
    for i, (dmg, name, clan) in enumerate(EXPECT["top"]["ships"]):
        got = damaged[i]
        c.check("top", f"#{i + 1} 伤害", got[0], dmg, f"interactions[{got[3]}] 父字段求和")
        c.check("top", f"#{i + 1} 玩家", got[1], name, "playersPublicInfo[1]")
        c.check("top", f"#{i + 1} 军团", got[2], clan, "playersPublicInfo[3]")

    # ---------- 左列 造成的伤害 ----------
    main_hits = sum(me[i] or 0 for i in (HITS_MAIN_AP, HITS_MAIN_CS, HITS_MAIN_HE))
    main_dmg = sum(me[i] or 0 for i in (DMG_MAIN_AP, DMG_MAIN_CS, DMG_MAIN_HE))
    main_shots = sum(me[i] or 0 for i in (SHOTS_MAIN_AP, SHOTS_MAIN_CS, SHOTS_MAIN_HE))
    c.check("left", "造成的伤害", me[TOTAL_DAMAGE], 131688, "public[438]")
    c.check("left", "主炮组 命中", main_hits, 53, "68+69+70")
    c.check("left", "主炮组 伤害", main_dmg, 91060, "160+161+162")
    c.check("left", "主炮组 射击数", main_shots, 180, "35+36+37")
    c.check("left", "HE 命中", me[HITS_MAIN_HE], 53, "public[70]")
    c.check("left", "HE 伤害", me[DMG_MAIN_HE], 91060, "public[162]")
    c.check("left", "AP 命中", me[HITS_MAIN_AP], 0, "public[68]")
    c.check("left", "AP 伤害", me[DMG_MAIN_AP], 0, "public[160]")
    c.check("left", "炮弹射击数(HE)", me[SHOTS_MAIN_HE], 180, "public[37]")
    c.check("left", "空袭 命中", me[98] or 0, 0, "public[98] hits_dbomb_airsupport")
    c.check("left", "空袭 伤害", me[DMG_DBOMB_AIRSUPPORT] or 0, 0, "public[203]")
    c.check("left", "深水炸弹 命中", me[HITS_DBOMB] or 0, 0, "public[89]")
    c.check("left", "深水炸弹 伤害", (me[DMG_DBOMB_DIRECT] or 0) + (me[DMG_DBOMB_SPLASH] or 0), 0, "183+184")
    c.check("left", "投掷的炸弹", me[SHOTS_DBOMB] or 0, 0, "public[63] shots_dbomb")
    c.check("left", "次要武器 命中", sum(me[i] or 0 for i in (71, 72, 73, 74, 75, 76)), 0, "public[71..76]")
    c.check("left", "次要武器 伤害", sum(me[i] or 0 for i in (163, 164, 165, 166, 167, 168)), 0, "public[163..168]")
    c.check("left", "次要 HE 命中", me[HITS_ATBA_HE] or 0, 0, "public[73]")
    c.check("left", "次要 HE 伤害", me[DMG_ATBA_HE] or 0, 0, "public[165]")
    c.check("left", "次要 射击数", sum(me[i] or 0 for i in (38, 39, 40, 41, 42, 43)), 0, "public[38..43]")
    other = (me[TOTAL_DAMAGE] or 0) - main_dmg - sum(me[i] or 0 for i in (163, 164, 165))
    c.check("left", "其它 伤害", other, 40628, "总伤害 - 主炮 - 副炮")
    c.check("left", "火灾 次数", me[HITS_FIRE], 10, "public[87]")
    c.check("left", "火灾 伤害", me[DMG_FIRE], 40628, "public[181]")
    plane_dmg = (me[DMG_AIRDEFENSE] or 0) + (me[DMG_PLANES_BY_PLANE] or 0)
    c.check("left", "对飞机造成的伤害", plane_dmg, 3226, "434+435")
    c.check("left", "对空防御", me[DMG_AIRDEFENSE], 3226, "public[434]")

    # ---------- 中列 ----------
    c.check("mid", "已摧毁战舰", me[SHIPS_KILLED], 0, "public[32]")
    c.check("mid", "伤害的战舰", sum(1 for e in enemies if e[0] > 0), 6, "interactions 父字段伤害>0 计数")
    c.check("mid", "击毁飞机", (me[PLANES_BY_SHIP] or 0) + (me[PLANES_BY_PLANE] or 0), 2, "292+293")
    c.check("mid", "击毁飞机子行(推测:机型)", me[480] or 0, 2, "public[480] planes_killed_fighters；亦可解释为 292")
    c.check("mid", "侦察伤害", me[SCOUTING], 44563, "public[424]")
    c.check("mid", "潜在伤害", sum(me[i] or 0 for i in (AGRO_ART, AGRO_TPD, AGRO_AIR, AGRO_DBOMB)), 2921050, "428+429+430+431")
    c.check("mid", "侦察航空中队数", me[FIRST_PLANES_SPOTTED_BY_SHIP], 3, "public[28]（不是 226；226 是文档‘有值条数’列）")
    c.check("mid", "占领点数", (me[CP_CAPTURE], me[TEAM_CAPTURE]), (0, 60), "426/432")
    c.check("mid", "防御点数", (me[CP_DROPPED], me[TEAM_DROPPED]), (8, 79), "427/433")
    c.check("mid", "目标点数", sum(me[i] or 0 for i in VICTORY_POINTS), 0, "sum(public[443..477])")
    start = datetime.fromtimestamp(d["commonList"][2], tz=timezone(timedelta(hours=8)))
    c.check("mid", "开始时间", start.strftime("%H:%M"), "23:56", "commonList[2] → UTC+8")
    c.check("mid", "战斗持续时间", d["commonList"][8], 756, "commonList[8]")
    c.check("mid", "战斗消耗时间", me[LIFE_TIME], 756.0, "public[22]")
    c.check("mid", "航行距离 km", round(me[DISTANCE], 2), 39.78, "public[23] 本身已是公里（39.783），不要再 /1000")

    # ---------- 右列 受到的伤害 ----------
    # UI 的“火炮”按弹种归组：HE = 主炮 HE + 副炮 HE(+manual)，AP = 主炮 AP + 副炮 AP(+manual)
    gun_he_hits = (me[RECV_HITS_MAIN_HE] or 0) + (me[RECV_HITS_ATBA_HE] or 0)
    gun_he_dmg = (me[RECV_DMG_MAIN_HE] or 0) + (me[RECV_DMG_ATBA_HE] or 0)
    gun_ap_hits = (me[RECV_HITS_MAIN_AP] or 0) + (me[RECV_HITS_ATBA_AP] or 0)
    gun_ap_dmg = (me[RECV_DMG_MAIN_AP] or 0) + (me[RECV_DMG_ATBA_AP] or 0)
    c.check("right", "HE 命中", gun_he_hits, 8, "106+109")
    c.check("right", "HE 伤害", gun_he_dmg, 8759, "208+223")
    c.check("right", "AP 命中", gun_ap_hits, 58, "104+107")
    c.check("right", "AP 伤害", gun_ap_dmg, 122975, "206+221")
    c.check("right", "火炮 命中", gun_he_hits + gun_ap_hits, 66, "HE+AP")
    c.check("right", "火炮 伤害", gun_he_dmg + gun_ap_dmg, 131734, "HE+AP")
    c.check("right", "火箭 命中", me[RECV_HITS_ROCKET], 1, "public[129]")
    c.check("right", "火箭 伤害", me[RECV_DMG_ROCKET], 933, "public[238]")
    incaps = sum(me[i] or 0 for i in (RECV_BREAKS_ART, RECV_BREAKS_TPD, RECV_BREAKS_ATBA, RECV_BREAKS_AA, RECV_BREAKS_DC))
    c.check("right", "瘫痪", incaps, 1, "sum(public[284..288])")
    c.check("right", "瘫痪子行(唯一非零项)", me[RECV_BREAKS_AA], 1, "public[287] received_module_breaks_air_defense")
    c.check("right", "损失飞机数", me[PLANES_LOST], 0, "public[490] planes_lost")
    # 受到伤害总额：顶层类别相加；不含 _avia/_alt/_airsupport/_manual 子项，避免重复计数
    top_recv = (
        sum(me[i] or 0 for i in (RECV_DMG_MAIN_AP, RECV_DMG_MAIN_CS, RECV_DMG_MAIN_HE))
        + sum(me[i] or 0 for i in RECV_DMG_TPD)
        + (me[RECV_DMG_BOMB] or 0)
        + (me[RECV_DMG_TBOMB] or 0)
        + (me[RECV_DMG_RAM] or 0)
        + sum(me[i] or 0 for i in (RECV_DMG_ATBA_AP, RECV_DMG_ATBA_CS, RECV_DMG_ATBA_HE))
        + (me[RECV_DMG_FIRE] or 0)
        + (me[RECV_DMG_FLOOD] or 0)
        + sum(me[i] or 0 for i in RECV_DMG_EVENT)
        + (me[RECV_DMG_ROCKET] or 0)
        + (me[RECV_DMG_DBOMB_AIRSUPPORT] or 0)
        + (me[RECV_DMG_MISSILE] or 0)
    )
    c.check("right", "受到的伤害", top_recv, 132667, "顶层类别求和（不含 _avia 子项）")

    # ---------- 个人页战斗表现 ----------
    c.check("personal", "伤害", me[TOTAL_DAMAGE], 131688, "public[438]")
    c.check("personal", "协助摧毁", me[RIBBON_ASSIST], 1, "public[547] RIBBON_ASSIST")
    c.check("personal", "使敌舰起火", me[RIBBON_BURN], 10, "public[499] RIBBON_BURN")
    c.check("personal", "已发现", me[RIBBON_DETECTED], 3, "public[512] RIBBON_DETECTED")
    c.check("personal", "命中", me[RIBBON_MAIN_CALIBER], 53, "public[493] RIBBON_MAIN_CALIBER")
    c.check("personal", "击落", me[RIBBON_PLANE], 2, "public[496] RIBBON_PLANE")
    c.check("personal", "防御", me[RIBBON_BASE_DEFENSE], 1, "public[502] RIBBON_BASE_DEFENSE")

    # ---------- 队伍成绩页 ----------
    winner = d["commonList"][3]
    our = sorted([(a[EXP], a[SHIPS_KILLED], (a[PLANES_BY_SHIP] or 0) + (a[PLANES_BY_PLANE] or 0))
                  for a in d["playersPublicInfo"].values() if a[TEAM] != winner], reverse=True)
    enemy = sorted([(a[EXP], a[SHIPS_KILLED], (a[PLANES_BY_SHIP] or 0) + (a[PLANES_BY_PLANE] or 0))
                    for a in d["playersPublicInfo"].values() if a[TEAM] == winner], reverse=True)
    c.check("team", "我方 12 行 (exp,kills,planes)", our, EXPECT["team_our"], "按 exp 降序；exp=416")
    c.check("team", "敌方 12 行 (exp,kills,planes)", enemy, EXPECT["team_enemy"], "按 exp 降序；exp=416")
    first_enemy = max((a[EXP], a[RAW_EXP]) for a in d["playersPublicInfo"].values() if a[TEAM] == winner)
    c.check("team", "敌方第一行 exp", first_enemy[0], 2142, "public[416]")
    c.check("team", "敌方第一行 raw_exp", first_enemy[1], 1428, "public[415]")

    # ---------- 误读反例（这些“错误公式”会得到截图不同的数） ----------
    traps = []
    all_recv = sum((me[i] or 0) for i in range(206, 272))
    traps.append(("把所有 received_damage_* 相加", all_recv, 132667, "239 rocket_avia 与 238 重复计数"))
    traps.append(("用 module_breaks 当瘫痪", me[MODULE_BREAKS], 1, "272=39 是你打坏敌方模块，不是自己被瘫痪"))
    traps.append(("用 ships_lost 当损失飞机", me[SHIPS_LOST], 0, "489=1 是损失舰船；490=0 才是飞机"))
    # interactions 里所有 damage_*（含飞机伤害、含 _const/_bubble/_alt 子项）
    all_it_dmg = list(range(49, 96)) + list(range(217, 237))
    naive_it = sum(sum(v[i] for i in all_it_dmg) for v in it.values())
    traps.append(("interactions 所有 damage_* 相加", naive_it, 131688,
                  "把对飞机的 damage_airdefense 等 6 个字段也算进舰船伤害"))
    traps.append(("interactions 所有 damage_* >0 的敌人数",
                  sum(1 for v in it.values() if sum(v[i] for i in all_it_dmg) > 0), 6,
                  "多算 1 艘只吃飞机伤害的航母"))
    traps.append(("把字段表第三列 226 当 first_planes_spotted 下标", me[226], 3,
                  "226 是文档的‘有值条数’列；下标是 28"))
    traps.append(("航行距离再 /1000", round(me[DISTANCE] * 1000, 2), 39.78,
                  "文档写成 39783.17 是单位误读；public[23] 已是 39.783 公里"))
    for name, actual, expected, why in traps:
        c.check_ne("trap", name, actual, expected, why)

    # ---------- 输出 ----------
    failed = [r for r in c.rows if not r["pass"]]
    width = max(len(r["name"]) for r in c.rows)
    for r in c.rows:
        mark = "PASS" if r["pass"] else "FAIL"
        print(f"[{mark}] {r['page']:9s} {r['name']:<{width}} 期望={r['expected']!r:<28} 实际={r['actual']!r:<28} {r['rule']}")
    print(f"\n{len(c.rows) - len(failed)}/{len(c.rows)} checks pass")
    out = HERE / "detailed-check.json"
    with out.open("w", encoding="utf-8") as f:
        json.dump({"battle": DUMP.name, "checks": c.rows, "all_pass": not failed}, f, ensure_ascii=False, indent=1)
    print(f"wrote {out}")
    return 0 if not failed else 1


if __name__ == "__main__":
    raise SystemExit(main())
