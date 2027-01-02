//! The decision for typical phones, **as if** every candidate had been approved.
//! Free memory is an assumption (a quarter to two thirds of physical memory), not a measure.
use model_policy::{candidates, choose, Choice, Phone};

fn main() {
    let mut models = candidates();
    models.iter_mut().for_each(|m| m.approved = true);
    println!("| MemTotal | 25 % libre | 40 % | 50 % | 65 % |\n|---:|---|---|---|---|");
    for physical in [1_900, 2_800, 3_700, 5_600, 7_500, 11_300, 15_200] {
        let cells: Vec<String> = [25, 40, 50, 65]
            .iter()
            .map(|share| {
                let phone = Phone {
                    physical,
                    available: physical * share / 100,
                    extension: 0,
                    low_ram: physical < 2_600,
                    arm64: true,
                    battery: 80,
                    charging: false,
                    saver: false,
                    heat: 0,
                };
                match choose(&phone, &models) {
                    Choice::Load { id, context } => format!("{id}, {context}"),
                    Choice::Engines(why) => format!("moteurs ({why:?})"),
                }
            })
            .collect();
        println!("| {physical} | {} |", cells.join(" | "));
    }
}
