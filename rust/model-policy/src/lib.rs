//! Prototype, not linked to the application: decides whether a local model may be loaded on
//! this phone at this moment. The answer is a local model or the local engines, nothing else:
//! there is no variant for a remote service, and there must never be one.
//!
//! Every figure in megabytes (1,048,576 bytes).

#![forbid(unsafe_code)]

/// What the phone says at the moment of the question. Never the figure on its box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Phone {
    /// `MemTotal`: physical memory, without the virtual extension.
    pub physical: u32,
    /// `MemAvailable`, now.
    pub available: u32,
    /// Extension on storage and compressed memory. Kept to be shown, never counted.
    pub extension: u32,
    /// Android declares this phone short of memory (Go edition).
    pub low_ram: bool,
    /// 64-bit ARM processor: the only one the inference engine is built for.
    pub arm64: bool,
    /// Battery, in percent.
    pub battery: u8,
    /// Connected to a charger.
    pub charging: bool,
    /// Battery saver asked by the learner.
    pub saver: bool,
    /// Android thermal status: 0 none, 1 light, 2 moderate, 3 severe and above.
    pub heat: u8,
}

/// A model file the learner has put on the phone.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    /// Stable name.
    pub id: &'static str,
    /// Memory used at the peak with the shortest context, everything included.
    pub peak: u32,
    /// Extra memory for each further 1,024 tokens of context.
    pub per_context: u32,
    /// The peak was read on a real phone. Otherwise it is an estimate and gets a wider margin.
    pub measured: bool,
    /// Passed the pedagogical and technical validation. Without it, never offered to a learner.
    pub approved: bool,
    /// Rank from the evaluations: the higher, the better the teaching.
    pub quality: u8,
}

/// Why the local engines work alone. Shown to the learner in plain words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// No model on the phone, or none that passed the validation.
    NoApprovedModel,
    /// Processor or memory too small, whatever the moment.
    PhoneTooSmall,
    /// Would fit, but other applications hold the memory now.
    MemoryBusy,
    /// Too hot.
    TooHot,
    /// Battery low, or battery saver on.
    SavingBattery,
}

/// The decision. Reading, notions, calculation, exercises and progress work in both cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Load this model, with this many tokens of context.
    Load {
        /// Name of the model.
        id: &'static str,
        /// Tokens of context.
        context: u32,
    },
    /// The engines written in Rust, alone.
    Engines(Why),
}

/// Contexts tried, longest first. A part of a course and its exercise hold in the shortest.
const CONTEXTS: [u32; 3] = [4096, 2048, 1024];
/// Below this, Android and the course itself need everything.
const SMALLEST: u32 = 2_600;

/// Left to Android, to DivNova and to an open PDF.
fn reserve(physical: u32) -> u32 {
    (physical / 8).max(600)
}

/// Memory to plan for: a figure never read on a phone gets a third more.
fn need(model: &Model, context: u32) -> u32 {
    let plain = model.peak + model.per_context * (context - 1024) / 1024;
    if model.measured {
        plain
    } else {
        plain + plain / 3
    }
}

/// The best model this phone can carry now, or the local engines.
#[must_use]
pub fn choose(phone: &Phone, models: &[Model]) -> Choice {
    let mut ready: Vec<&Model> = models.iter().filter(|m| m.approved).collect();
    if ready.is_empty() {
        return Choice::Engines(Why::NoApprovedModel);
    }
    // Half of the physical memory is what Android 17 grants a visible application on a 4 GB phone.
    let ceiling = phone.physical / 2;
    ready.retain(|m| need(m, 1024) <= ceiling);
    if !phone.arm64 || phone.low_ram || phone.physical < SMALLEST || ready.is_empty() {
        return Choice::Engines(Why::PhoneTooSmall);
    }
    if phone.heat >= 2 {
        return Choice::Engines(Why::TooHot);
    }
    if !phone.charging && (phone.saver || phone.battery < 20) {
        return Choice::Engines(Why::SavingBattery);
    }
    let room = phone.available.saturating_sub(reserve(phone.physical)).min(ceiling);
    ready.sort_by_key(|m| std::cmp::Reverse(m.quality));
    for model in ready {
        if let Some(context) = CONTEXTS.into_iter().find(|&c| need(model, c) <= room) {
            return Choice::Load { id: model.id, context };
        }
    }
    Choice::Engines(Why::MemoryBusy)
}

/// A loaded model must go at once: memory, heat or battery no longer allow it.
#[must_use]
pub fn must_unload(phone: &Phone) -> bool {
    phone.available < reserve(phone.physical) / 2 || phone.heat >= 3 || (!phone.charging && phone.battery < 10)
}

/// The models of the baseline. Peaks are **estimates** from file sizes, not phone measures.
/// None is approved: today every phone gets the local engines.
#[must_use]
pub fn candidates() -> Vec<Model> {
    let model = |id, peak, per_context, quality| Model {
        id,
        peak,
        per_context,
        measured: false,
        approved: false,
        quality,
    };
    vec![
        model("qwen35-08b-q4", 510 + 250, 60, 1),
        model("qwen35-2b-q4", 1221 + 300, 100, 2),
        model("gemma4-e2b-q3", 2422 + 300, 60, 3),
        model("gemma4-e2b-q4", 2963 + 300, 60, 4),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phone(physical: u32, available: u32) -> Phone {
        Phone {
            physical,
            available,
            extension: 0,
            low_ram: false,
            arm64: true,
            battery: 80,
            charging: false,
            saver: false,
            heat: 0,
        }
    }

    fn approved() -> Vec<Model> {
        let mut all = candidates();
        all.iter_mut().for_each(|m| m.approved = true);
        all
    }

    #[test]
    fn nothing_is_loaded_before_validation() {
        for physical in (1500..16_000).step_by(500) {
            assert_eq!(
                choose(&phone(physical, physical), &candidates()),
                Choice::Engines(Why::NoApprovedModel)
            );
        }
    }

    #[test]
    fn the_virtual_extension_never_changes_the_decision() {
        for physical in (1500..16_000).step_by(250) {
            for share in 1..10 {
                let plain = phone(physical, physical / 10 * share);
                let extended = Phone {
                    extension: 8192,
                    ..plain
                };
                assert_eq!(choose(&plain, &approved()), choose(&extended, &approved()));
                assert_eq!(must_unload(&plain), must_unload(&extended));
            }
        }
    }

    #[test]
    fn a_loaded_model_leaves_the_reserve_and_stays_under_half() {
        for physical in (1500..16_000).step_by(250) {
            for share in 1..10 {
                let now = phone(physical, physical / 10 * share);
                if let Choice::Load { id, context } = choose(&now, &approved()) {
                    let all = approved();
                    let used = need(all.iter().find(|m| m.id == id).unwrap(), context);
                    assert!(used + reserve(physical) <= now.available && used <= physical / 2);
                    assert!(!must_unload(&now));
                }
            }
        }
    }

    #[test]
    fn small_old_hot_or_empty_phones_keep_the_engines() {
        let fit = phone(11_500, 7_000);
        assert!(matches!(choose(&fit, &approved()), Choice::Load { .. }));
        for (changed, why) in [
            (phone(1_900, 1_200), Why::PhoneTooSmall),
            (Phone { low_ram: true, ..fit }, Why::PhoneTooSmall),
            (Phone { arm64: false, ..fit }, Why::PhoneTooSmall),
            (phone(11_500, 900), Why::MemoryBusy),
            (Phone { heat: 2, ..fit }, Why::TooHot),
            (Phone { battery: 15, ..fit }, Why::SavingBattery),
            (Phone { saver: true, ..fit }, Why::SavingBattery),
        ] {
            assert_eq!(choose(&changed, &approved()), Choice::Engines(why));
        }
    }

    #[test]
    fn heat_and_lack_of_memory_unload() {
        let fit = phone(5_600, 3_000);
        assert!(!must_unload(&fit));
        assert!(must_unload(&Phone { heat: 3, ..fit }));
        assert!(must_unload(&phone(5_600, 300)));
    }
}
