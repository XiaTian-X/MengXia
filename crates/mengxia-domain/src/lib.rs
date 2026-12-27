//! Pure MengXia domain model boundary.

#![forbid(unsafe_code)]

mod asset;
mod creative;
mod error;
mod plan;

pub use asset::*;
pub use creative::*;
pub use error::DomainError;
pub use plan::{
    AssetFact, BindingSource, CapabilityInput, ParameterSpec, ParameterValue, PlanCandidate,
    PlanError, PlanInput, PlannedCapability, PlannedSource, PlannedStep, ProjectSpecFact, Recipe,
    RecipeFact, RecipeRevision, RecipeStep, StepInput, WorkFact,
};
