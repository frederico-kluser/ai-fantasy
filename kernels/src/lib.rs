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
mod device;
#[cfg(all(target_arch = "nvptx64", feature = "disposition"))]
mod disposition;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "village",
        feature = "history",
        feature = "settlement",
        feature = "daily",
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
#[cfg(all(target_arch = "nvptx64", feature = "goal"))]
mod goal;
#[cfg(all(target_arch = "nvptx64", feature = "history"))]
mod history;
#[cfg(all(target_arch = "nvptx64", feature = "home"))]
mod home;
#[cfg(all(target_arch = "nvptx64", feature = "inventory"))]
mod inventory;
#[cfg(all(target_arch = "nvptx64", feature = "journey"))]
mod journey;
#[cfg(all(target_arch = "nvptx64", feature = "market"))]
mod market;
#[cfg(all(target_arch = "nvptx64", feature = "milling"))]
mod milling;
#[cfg(all(target_arch = "nvptx64", any(feature = "mind", feature = "journey")))]
mod mind;
#[cfg(all(target_arch = "nvptx64", feature = "moral"))]
mod moral;
#[cfg(all(target_arch = "nvptx64", feature = "payroll"))]
mod payroll;
#[cfg(all(target_arch = "nvptx64", feature = "plan"))]
mod plan;
#[cfg(target_arch = "nvptx64")]
#[path = "../probe/mod.rs"]
mod probe;
#[cfg(all(target_arch = "nvptx64", feature = "pulse"))]
mod pulse;
#[cfg(all(target_arch = "nvptx64", feature = "reason"))]
mod reason;
#[cfg(all(target_arch = "nvptx64", feature = "relation"))]
mod relation;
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
        feature = "pulse"
    )
))]
mod rules;

#[cfg(all(target_arch = "nvptx64", feature = "settlement"))]
mod settlement;
#[cfg(all(target_arch = "nvptx64", any(feature = "skill", feature = "milling")))]
mod skill;
#[cfg(all(target_arch = "nvptx64", feature = "space"))]
mod space;

#[cfg(all(target_arch = "nvptx64", feature = "village"))]
mod village;
#[cfg(all(target_arch = "nvptx64", feature = "vital"))]
mod vital;

#[cfg(all(target_arch = "nvptx64", any(feature = "pulse", feature = "entropy")))]
mod light;
#[cfg(all(target_arch = "nvptx64", feature = "pulse"))]
mod people;
#[cfg(all(
    target_arch = "nvptx64",
    any(feature = "exchange", feature = "space", feature = "pulse")
))]
mod ray;
#[cfg(all(target_arch = "nvptx64", any(feature = "entropy", feature = "pulse")))]
mod streams;
#[cfg(all(target_arch = "nvptx64", any(feature = "pulse", feature = "space")))]
mod terrain;
#[cfg(all(target_arch = "nvptx64", feature = "pulse"))]
mod weather;
