//! Diagnostic helper: print the derived Credits & XP columns for every replay
//! in a directory, as JSON.
//!
//! usage: dump_economy <replay-dir-or-file>

use std::path::PathBuf;

use serde_json::json;

use neoradar_infrastructure::read_battle_results;

fn main() {
    let input = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: dump_economy <replay-dir-or-file>"),
    );
    let mut files = Vec::new();
    if input.is_dir() {
        for entry in std::fs::read_dir(&input).expect("read dir") {
            let path = entry.expect("entry").path();
            if path.extension().and_then(|extension| extension.to_str()) == Some("wowsreplay") {
                files.push(path);
            }
        }
        files.sort();
    } else {
        files.push(input);
    }

    let mut output = Vec::new();
    for path in files {
        let file = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_default();
        match read_battle_results(&path) {
            Ok(results) => {
                let Some(economy) = results.economy else {
                    output.push(json!({ "file": file, "error": "no economy" }));
                    continue;
                };
                let columns: Vec<_> = economy
                    .columns
                    .iter()
                    .map(|column| {
                        json!({
                            "premium": column.premium,
                            "creditsEarned": column.credits_earned,
                            "creditsBonus": column.credits_bonus,
                            "creditsNet": column.credits_net,
                            "shipExpEarned": column.ship_exp_earned,
                            "shipExpBonus": column.ship_exp_bonus,
                            "shipExpTotal": column.ship_exp_total,
                            "freeExpTotal": column.free_exp_total,
                            "crewExpEarned": column.crew_exp_earned,
                            "crewExpBonus": column.crew_exp_bonus,
                            "crewExpTotal": column.crew_exp_total,
                            "eliteCommanderExp": column.elite_commander_exp,
                            "expensesTotal": column.expenses_total,
                        })
                    })
                    .collect();
                output.push(json!({
                    "file": file,
                    "baseCredits": economy.base_credits,
                    "baseExp": economy.base_exp,
                    "premiumType": economy.premium_type,
                    "personal": economy.personal,
                    "columns": columns,
                }));
            }
            Err(error) => output.push(json!({ "file": file, "error": error.to_string() })),
        }
    }

    println!(
        "{}",
        serde_json::to_string_pretty(&output).expect("serialize economy")
    );
}
