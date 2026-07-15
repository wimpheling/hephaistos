mod authorization;
mod decision;
mod lifecycle;
mod types;

pub use authorization::decide_action;
pub use lifecycle::{
    decide_agent_start, decide_delete_finalize, decide_instance_create, decide_instance_upgrade,
    decide_resource_attach, decide_resource_delete, decide_runtime_activation,
    plan_instance_delete,
};
pub use types::*;

// Proof harnesses are compiled only by `cargo kani`.
#[cfg(kani)]
mod proofs;
