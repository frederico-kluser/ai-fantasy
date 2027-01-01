//! Device-side Hermeneutic Core. The host can only submit bounded input records.
#![no_std]
#![feature(abi_ptx, stdarch_nvptx)]

#[cfg(not(target_arch = "nvptx64"))]
compile_error!("hermeneutic-kernels requires the nvptx64-nvidia-cuda target");

/// Compute capability used when rebuilding the device runtime and the shared schema.
pub use hermeneutic_schema::SM_89 as TARGET;

#[cfg(all(target_arch = "nvptx64", feature = "appraisal"))]
mod appraisal;
#[cfg(all(target_arch = "nvptx64", feature = "archive"))]
mod archive;
#[cfg(all(target_arch = "nvptx64", feature = "budget"))]
mod budget;
#[cfg(all(target_arch = "nvptx64", any(feature = "month", feature = "play")))]
mod bus;
#[cfg(all(target_arch = "nvptx64", feature = "cast"))]
mod cast;
#[cfg(all(target_arch = "nvptx64", feature = "chronicle"))]
mod chronicle;
#[cfg(all(target_arch = "nvptx64", feature = "cohort"))]
mod cohort;
#[cfg(all(target_arch = "nvptx64", feature = "credit"))]
mod credit;
#[cfg(all(target_arch = "nvptx64", feature = "customs"))]
mod customs;
#[cfg(all(target_arch = "nvptx64", feature = "daily"))]
mod daily;
#[cfg(target_arch = "nvptx64")]
#[allow(
    unsafe_code,
    reason = "Typed CUDA entry points and checked address primitives"
)]
#[cfg_attr(
    all(feature = "memory", not(feature = "village")),
    allow(dead_code, reason = "The memory probe has no row protocol")
)]
mod device;
#[cfg(all(target_arch = "nvptx64", feature = "direction"))]
mod direction;
#[cfg(all(target_arch = "nvptx64", feature = "disposition"))]
mod disposition;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "village",
        feature = "history",
        feature = "settlement",
        feature = "daily",
        feature = "month",
        feature = "cohort",
        feature = "family",
        feature = "disposition",
        feature = "risk",
        feature = "factory",
        feature = "market",
        feature = "milling",
        feature = "journey"
    )
))]
mod draws;
#[cfg(all(target_arch = "nvptx64", feature = "entropy"))]
mod entropy;
#[cfg(all(target_arch = "nvptx64", feature = "exchange"))]
mod exchange;
#[cfg(all(target_arch = "nvptx64", any(feature = "factory", feature = "milling")))]
mod factory;
#[cfg(all(target_arch = "nvptx64", feature = "family"))]
mod family;
#[cfg(all(target_arch = "nvptx64", feature = "finance"))]
mod finance;
#[cfg(all(target_arch = "nvptx64", feature = "floor"))]
mod floor;
#[cfg(all(target_arch = "nvptx64", any(feature = "play", feature = "interval")))]
mod frame;
#[cfg(all(target_arch = "nvptx64", feature = "goal"))]
mod goal;
#[cfg(all(target_arch = "nvptx64", feature = "history"))]
#[cfg_attr(
    all(feature = "clock", not(feature = "village")),
    path = "clock/mod.rs"
)]
#[cfg_attr(
    all(
        not(feature = "village"),
        not(feature = "clock"),
        any(
            feature = "geography",
            feature = "resident",
            feature = "planning",
            feature = "production",
            feature = "encounter",
            feature = "trade"
        )
    ),
    path = "market_history/mod.rs"
)]
mod history;
#[cfg(all(target_arch = "nvptx64", feature = "home"))]
mod home;
#[cfg(all(target_arch = "nvptx64", feature = "impact"))]
mod impact;
#[cfg(all(target_arch = "nvptx64", feature = "insight"))]
mod insight;
#[cfg(all(target_arch = "nvptx64", feature = "interval"))]
mod interval;
#[cfg(all(target_arch = "nvptx64", feature = "inventory"))]
mod inventory;
#[cfg(all(target_arch = "nvptx64", feature = "journey"))]
mod journey;
#[cfg(all(target_arch = "nvptx64", feature = "march"))]
mod march;
#[cfg(all(target_arch = "nvptx64", feature = "market"))]
mod market;
#[cfg(all(target_arch = "nvptx64", feature = "memory"))]
#[path = "../memory/mod.rs"]
#[allow(unsafe_code, reason = "Audited accesses through one root record")]
mod memory;
#[cfg(all(target_arch = "nvptx64", feature = "menu"))]
mod menu;
#[cfg(all(target_arch = "nvptx64", feature = "milling"))]
mod milling;
#[cfg(all(target_arch = "nvptx64", any(feature = "mind", feature = "journey")))]
mod mind;
#[cfg(all(target_arch = "nvptx64", feature = "month"))]
mod month;
#[cfg(all(target_arch = "nvptx64", feature = "moral"))]
mod moral;
#[cfg(all(target_arch = "nvptx64", feature = "payroll"))]
mod payroll;
#[cfg(all(target_arch = "nvptx64", feature = "plan"))]
mod plan;
#[cfg(all(target_arch = "nvptx64", feature = "play"))]
mod play;
#[cfg(target_arch = "nvptx64")]
#[path = "../probe/mod.rs"]
mod probe;
#[cfg(all(target_arch = "nvptx64", any(feature = "pulse", feature = "march")))]
mod pulse;
#[cfg(all(target_arch = "nvptx64", feature = "reason"))]
mod reason;
#[cfg(all(target_arch = "nvptx64", feature = "relation"))]
mod relation;
#[cfg(all(target_arch = "nvptx64", feature = "response"))]
mod response;
#[cfg(all(target_arch = "nvptx64", feature = "reunion"))]
mod reunion;
#[cfg(all(target_arch = "nvptx64", feature = "risk"))]
mod risk;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "history",
        feature = "archive",
        feature = "settlement",
        feature = "credit",
        feature = "home",
        feature = "daily",
        feature = "vital",
        feature = "cohort",
        feature = "family",
        feature = "mind",
        feature = "disposition",
        feature = "appraisal",
        feature = "reason",
        feature = "goal",
        feature = "risk",
        feature = "moral",
        feature = "plan",
        feature = "skill",
        feature = "inventory",
        feature = "factory",
        feature = "payroll",
        feature = "market",
        feature = "finance",
        feature = "budget",
        feature = "exchange",
        feature = "relation",
        feature = "milling",
        feature = "customs",
        feature = "journey",
        feature = "entropy",
        feature = "space",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march",
        feature = "month",
        feature = "play"
    )
))]
mod rules;
#[cfg(all(
    target_arch = "nvptx64",
    any(feature = "play", feature = "interval", feature = "month")
))]
mod tape;
#[cfg(all(target_arch = "nvptx64", feature = "utility"))]
mod utility;
#[cfg(all(target_arch = "nvptx64", any(feature = "month", feature = "play")))]
mod vars;
#[cfg(all(target_arch = "nvptx64", feature = "verdict"))]
mod verdict;
#[cfg(all(target_arch = "nvptx64", feature = "voice"))]
mod voice;

#[cfg(all(target_arch = "nvptx64", feature = "settlement"))]
mod settlement;
#[cfg(all(target_arch = "nvptx64", any(feature = "skill", feature = "milling")))]
mod skill;
#[cfg(all(
    target_arch = "nvptx64",
    any(feature = "space", feature = "direction", feature = "march")
))]
mod space;

#[cfg(all(target_arch = "nvptx64", feature = "village"))]
mod village;
#[cfg(all(target_arch = "nvptx64", feature = "vital"))]
mod vital;

#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "voice",
        feature = "space",
        feature = "insight",
        feature = "direction",
        feature = "march"
    )
))]
mod acoustics;
#[cfg(all(target_arch = "nvptx64", any(feature = "utility", feature = "verdict")))]
mod alternative;
#[cfg(all(target_arch = "nvptx64", any(feature = "chronicle", feature = "cast")))]
mod backstory;
#[cfg(all(
    target_arch = "nvptx64",
    any(feature = "interval", feature = "reunion", feature = "march")
))]
mod campaign;
#[cfg(all(target_arch = "nvptx64", any(feature = "impact", feature = "march")))]
mod changes;
#[cfg(all(target_arch = "nvptx64", any(feature = "pulse", feature = "direction")))]
mod conduct;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "pulse",
        feature = "entropy",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march"
    )
))]
mod light;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "floor",
        feature = "impact",
        feature = "insight",
        feature = "utility",
        feature = "direction"
    )
))]
mod motivation;
#[cfg(all(target_arch = "nvptx64", any(feature = "cast", feature = "reunion")))]
mod opening;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march",
        feature = "play"
    )
))]
mod people;
#[cfg(all(target_arch = "nvptx64", any(feature = "response", feature = "menu")))]
mod persuasion;
#[cfg(all(target_arch = "nvptx64", any(feature = "menu", feature = "utility")))]
mod preference;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "exchange",
        feature = "space",
        feature = "pulse",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march"
    )
))]
mod ray;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march"
    )
))]
mod scene;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "entropy",
        feature = "pulse",
        feature = "cast",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march"
    )
))]
mod streams;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "pulse",
        feature = "space",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march"
    )
))]
mod terrain;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction"
    )
))]
mod utterance;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "play",
        feature = "floor"
    )
))]
mod verbs;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "pulse",
        feature = "floor",
        feature = "voice",
        feature = "response",
        feature = "impact",
        feature = "chronicle",
        feature = "interval",
        feature = "reunion",
        feature = "insight",
        feature = "menu",
        feature = "utility",
        feature = "verdict",
        feature = "direction",
        feature = "march"
    )
))]
mod weather;
