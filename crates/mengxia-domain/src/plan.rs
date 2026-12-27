//! Bounded, deterministic planning over caller-supplied facts. A candidate
//! proves neither that a revision exists nor that an operation is permitted.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use mengxia_types::Id;

use crate::{
    Asset, AssetRevision, ContentKind, Project, ProjectSpecRevision, WorkItem, WorkRevision,
};

const ITEMS: usize = 64;
const PER_ITEM: usize = 16;
const STEP_FIELDS: usize = 512;
const CATALOG_FIELDS: usize = 3_072;
const TEXT_BYTES: usize = 65_536;
const NAME_BYTES: usize = 32;
const KIND_BYTES: usize = 64;
const CAPABILITY_BYTES: usize = 128;

pub enum Recipe {}
pub enum RecipeRevision {}
pub enum RecipeStep {}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct WorkFact {
    pub project: Id<Project>,
    pub item: Id<WorkItem>,
    pub revision: Id<WorkRevision>,
    pub sequence: u32,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct ProjectSpecFact {
    pub project: Id<Project>,
    pub revision: Id<ProjectSpecRevision>,
    pub sequence: u32,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct RecipeFact {
    pub id: Id<Recipe>,
    pub revision: Id<RecipeRevision>,
    pub sequence: u32,
}

#[derive(Clone, Copy)]
pub struct AssetFact<'a> {
    pub asset: Id<Asset>,
    pub revision: Id<AssetRevision>,
    pub kind: &'a str,
}

/// Unsupported declarations and values must survive input adaptation until
/// validation. Dropping one could turn a constrained request into another one.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum ParameterSpec {
    Boolean,
    Integer { min: i64, max: i64 },
    Unsupported,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum ParameterValue {
    Boolean(bool),
    Integer(i64),
    Unsupported,
}

#[derive(Clone, Copy)]
pub struct CapabilityInput<'a> {
    pub id: &'a str,
    pub inputs: &'a [(&'a str, &'a str)],
    pub outputs: &'a [(&'a str, &'a str)],
    pub parameters: &'a [(&'a str, ParameterSpec)],
}

#[derive(Clone, Copy)]
pub enum BindingSource<'a> {
    Asset {
        asset: Id<Asset>,
        revision: Id<AssetRevision>,
    },
    Step {
        step: Id<RecipeStep>,
        output: &'a str,
    },
}

#[derive(Clone, Copy)]
pub struct StepInput<'a> {
    pub id: Id<RecipeStep>,
    pub capability: &'a str,
    pub dependencies: &'a [Id<RecipeStep>],
    pub bindings: &'a [(&'a str, BindingSource<'a>)],
    pub parameters: &'a [(&'a str, ParameterValue)],
    pub has_provider_constraint: bool,
}

#[derive(Clone, Copy)]
pub struct PlanInput<'a> {
    pub format_version: u32,
    pub work: WorkFact,
    pub spec: ProjectSpecFact,
    pub recipe: RecipeFact,
    pub assets: &'a [AssetFact<'a>],
    pub catalog: &'a [CapabilityInput<'a>],
    pub steps: &'a [StepInput<'a>],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlanError {
    LimitExceeded,
    InvalidShape,
    Duplicate,
    ContextMismatch,
    UnknownCapability,
    InvalidDependency,
    InvalidBinding,
    InvalidParameter,
    Cycle,
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for PlanError {}

#[derive(Clone, Eq, PartialEq)]
pub struct PlannedCapability {
    inputs: BTreeMap<String, ContentKind>,
    outputs: BTreeMap<String, ContentKind>,
    parameters: BTreeMap<String, ParameterSpec>,
}

impl PlannedCapability {
    pub fn inputs(&self) -> &BTreeMap<String, ContentKind> {
        &self.inputs
    }
    pub fn outputs(&self) -> &BTreeMap<String, ContentKind> {
        &self.outputs
    }
    pub fn parameters(&self) -> &BTreeMap<String, ParameterSpec> {
        &self.parameters
    }
}

#[derive(Clone, Eq, PartialEq)]
pub enum PlannedSource {
    Asset {
        asset: Id<Asset>,
        revision: Id<AssetRevision>,
    },
    Step {
        step: Id<RecipeStep>,
        output: String,
    },
}

#[derive(Clone, Eq, PartialEq)]
pub struct PlannedStep {
    id: Id<RecipeStep>,
    capability: String,
    dependencies: Vec<Id<RecipeStep>>,
    bindings: BTreeMap<String, PlannedSource>,
    parameters: BTreeMap<String, ParameterValue>,
}

impl PlannedStep {
    pub fn id(&self) -> Id<RecipeStep> {
        self.id
    }
    pub fn capability(&self) -> &str {
        &self.capability
    }
    pub fn dependencies(&self) -> &[Id<RecipeStep>] {
        &self.dependencies
    }
    pub fn bindings(&self) -> &BTreeMap<String, PlannedSource> {
        &self.bindings
    }
    pub fn parameters(&self) -> &BTreeMap<String, ParameterValue> {
        &self.parameters
    }
}

/// An owned snapshot. Only the checked constructor can create one.
///
/// The public entry point and read-only view compile together.
///
/// ```
/// use mengxia_domain::{PlanCandidate, PlanInput, RecipeStep};
/// use mengxia_types::Id;
/// fn read(input: PlanInput<'_>) -> Result<Id<RecipeStep>, mengxia_domain::PlanError> {
///     let plan = PlanCandidate::build(input)?;
///     Ok(plan.steps()[0].id())
/// }
/// ```
///
/// Private storage cannot be forged using struct update syntax.
///
/// ```compile_fail,E0451
/// use mengxia_domain::{PlanCandidate, PlanInput, RecipeStep};
/// use mengxia_types::Id;
/// fn read(input: PlanInput<'_>) -> Result<Id<RecipeStep>, mengxia_domain::PlanError> {
///     let plan = PlanCandidate::build(input)?;
///     let plan = PlanCandidate { steps: Vec::new(), ..plan };
///     Ok(plan.steps()[0].id())
/// }
/// ```
///
/// The accessor does not permit replacing steps.
///
/// ```compile_fail,E0594
/// use mengxia_domain::{PlanCandidate, PlanInput, RecipeStep};
/// use mengxia_types::Id;
/// fn read(input: PlanInput<'_>) -> Result<Id<RecipeStep>, mengxia_domain::PlanError> {
///     let plan = PlanCandidate::build(input)?;
///     plan.steps()[0] = plan.steps()[0].clone();
///     Ok(plan.steps()[0].id())
/// }
/// ```
///
/// A recipe revision cannot serve as a step identity.
///
/// ```compile_fail,E0308
/// use mengxia_domain::{PlanCandidate, PlanInput, RecipeStep};
/// use mengxia_types::Id;
/// fn read(input: PlanInput<'_>) -> Result<Id<RecipeStep>, mengxia_domain::PlanError> {
///     let plan = PlanCandidate::build(input)?;
///     Ok(plan.recipe().revision)
/// }
/// ```
#[derive(Clone, Eq, PartialEq)]
pub struct PlanCandidate {
    format_version: u32,
    work: WorkFact,
    spec: ProjectSpecFact,
    recipe: RecipeFact,
    assets: BTreeMap<Id<AssetRevision>, (Id<Asset>, ContentKind)>,
    capabilities: BTreeMap<String, PlannedCapability>,
    steps: Vec<PlannedStep>,
}

// Do not include revision IDs, port names or parameter values in diagnostics.
macro_rules! redacted_debug {
    ($($ty:ident),+ $(,)?) => {
        $(impl fmt::Debug for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($ty), " { .. }"))
            }
        })+
    };
}

redacted_debug!(
    WorkFact,
    ProjectSpecFact,
    RecipeFact,
    ParameterSpec,
    ParameterValue,
    PlannedSource,
    PlannedCapability,
    PlannedStep,
    PlanCandidate,
);

impl PlanCandidate {
    pub fn format_version(&self) -> u32 {
        self.format_version
    }
    pub fn work(&self) -> WorkFact {
        self.work
    }
    pub fn spec(&self) -> ProjectSpecFact {
        self.spec
    }
    pub fn recipe(&self) -> RecipeFact {
        self.recipe
    }
    pub fn assets(&self) -> &BTreeMap<Id<AssetRevision>, (Id<Asset>, ContentKind)> {
        &self.assets
    }
    pub fn capabilities(&self) -> &BTreeMap<String, PlannedCapability> {
        &self.capabilities
    }
    pub fn steps(&self) -> &[PlannedStep] {
        &self.steps
    }
}

// Meter raw slices before parsing, copying, sorting, or removing duplicates.
fn charge(total: &mut usize, amount: usize, local: usize, limit: usize) -> Result<(), PlanError> {
    if amount > local {
        return Err(PlanError::LimitExceeded);
    }
    *total = total
        .checked_add(amount)
        .filter(|&n| n <= limit)
        .ok_or(PlanError::LimitExceeded)?;
    Ok(())
}

fn check_limits(input: &PlanInput<'_>) -> Result<(), PlanError> {
    if input.assets.len() > ITEMS || input.steps.len() > ITEMS || input.catalog.len() > ITEMS {
        return Err(PlanError::LimitExceeded);
    }
    let mut bytes = 0;
    let mut text = |s: &str, limit| charge(&mut bytes, s.len(), limit, TEXT_BYTES);
    for asset in input.assets {
        text(asset.kind, KIND_BYTES)?;
    }
    let mut fields = 0;
    for cap in input.catalog {
        text(cap.id, CAPABILITY_BYTES)?;
        for ports in [cap.inputs, cap.outputs] {
            charge(&mut fields, ports.len(), PER_ITEM, CATALOG_FIELDS)?;
            for (name, kind) in ports {
                text(name, NAME_BYTES)?;
                text(kind, KIND_BYTES)?;
            }
        }
        charge(&mut fields, cap.parameters.len(), PER_ITEM, CATALOG_FIELDS)?;
        for (name, _) in cap.parameters {
            text(name, NAME_BYTES)?;
        }
    }
    let (mut edges, mut bindings, mut arguments) = (0, 0, 0);
    for step in input.steps {
        charge(&mut edges, step.dependencies.len(), PER_ITEM, STEP_FIELDS)?;
        charge(&mut bindings, step.bindings.len(), PER_ITEM, STEP_FIELDS)?;
        charge(&mut arguments, step.parameters.len(), PER_ITEM, STEP_FIELDS)?;
        text(step.capability, CAPABILITY_BYTES)?;
        for (name, source) in step.bindings {
            text(name, NAME_BYTES)?;
            if let BindingSource::Step { output, .. } = source {
                text(output, NAME_BYTES)?;
            }
        }
        for (name, _) in step.parameters {
            text(name, NAME_BYTES)?;
        }
    }
    Ok(())
}

fn valid_name(name: &str) -> bool {
    name.len() <= NAME_BYTES
        && name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn valid_capability(id: &str) -> bool {
    let Some((name, version)) = id.split_once('@') else {
        return false;
    };
    let mut parts = name.split('.');
    (2..=8).contains(&parts.clone().count())
        && parts.all(valid_name)
        && !version.starts_with('0')
        && version.bytes().all(|b| b.is_ascii_digit())
        && version.parse::<u32>().is_ok()
}

fn content_kind(kind: &str) -> Result<ContentKind, PlanError> {
    ContentKind::new(kind).map_err(|_| PlanError::InvalidShape)
}

// Remember duplicates until *all* input shapes have passed, even for unused
// catalog entries. A malformed item always wins over an earlier duplicate.
fn named<T: Copy, U>(
    items: &[(&str, T)],
    duplicate: &mut bool,
    convert: impl Fn(T) -> Result<U, PlanError>,
) -> Result<BTreeMap<String, U>, PlanError> {
    let mut result = BTreeMap::new();
    for &(name, item) in items {
        if !valid_name(name) {
            return Err(PlanError::InvalidShape);
        }
        *duplicate |= result.insert(name.to_owned(), convert(item)?).is_some();
    }
    Ok(result)
}

impl PlannedCapability {
    fn parse(input: &CapabilityInput<'_>, duplicate: &mut bool) -> Result<Self, PlanError> {
        if input.outputs.is_empty() || !valid_capability(input.id) {
            return Err(PlanError::InvalidShape);
        }
        Ok(Self {
            inputs: named(input.inputs, duplicate, content_kind)?,
            outputs: named(input.outputs, duplicate, content_kind)?,
            parameters: named(input.parameters, duplicate, |spec| match spec {
                ParameterSpec::Boolean => Ok(spec),
                ParameterSpec::Integer { min, max } if min <= max => Ok(spec),
                _ => Err(PlanError::InvalidShape),
            })?,
        })
    }
}

impl PlannedStep {
    fn parse(input: &StepInput<'_>, duplicate: &mut bool) -> Result<Self, PlanError> {
        if input.has_provider_constraint || !valid_capability(input.capability) {
            return Err(PlanError::InvalidShape);
        }
        let mut dependencies = input.dependencies.to_vec();
        dependencies.sort_unstable();
        *duplicate |= dependencies.windows(2).any(|ids| ids[0] == ids[1]);
        Ok(Self {
            id: input.id,
            capability: input.capability.to_owned(),
            dependencies,
            bindings: named(input.bindings, duplicate, |source| match source {
                BindingSource::Asset { asset, revision } => {
                    Ok(PlannedSource::Asset { asset, revision })
                }
                BindingSource::Step { step, output } if valid_name(output) => {
                    Ok(PlannedSource::Step {
                        step,
                        output: output.to_owned(),
                    })
                }
                _ => Err(PlanError::InvalidShape),
            })?,
            parameters: named(input.parameters, duplicate, |value| match value {
                ParameterValue::Unsupported => Err(PlanError::InvalidShape),
                _ => Ok(value),
            })?,
        })
    }
}

type Steps = BTreeMap<Id<RecipeStep>, PlannedStep>;
type Assets = BTreeMap<Id<AssetRevision>, (Id<Asset>, ContentKind)>;
type Catalog = BTreeMap<String, PlannedCapability>;

impl PlanCandidate {
    /// Resolve only the data and order explicitly supplied by the caller.
    pub fn build(input: PlanInput<'_>) -> Result<Self, PlanError> {
        check_limits(&input)?;
        if input.format_version != 1
            || input.steps.is_empty()
            || input.catalog.is_empty()
            || input.work.sequence == 0
            || input.spec.sequence == 0
            || input.recipe.sequence == 0
        {
            return Err(PlanError::InvalidShape);
        }
        let mut duplicate = false;
        let mut assets = Assets::new();
        for fact in input.assets {
            let value = (fact.asset, content_kind(fact.kind)?);
            duplicate |= assets.insert(fact.revision, value).is_some();
        }
        let mut capabilities = Catalog::new();
        for cap in input.catalog {
            let parsed = PlannedCapability::parse(cap, &mut duplicate)?;
            duplicate |= capabilities.insert(cap.id.to_owned(), parsed).is_some();
        }
        let mut steps = Steps::new();
        for step in input.steps {
            let parsed = PlannedStep::parse(step, &mut duplicate)?;
            duplicate |= steps.insert(step.id, parsed).is_some();
        }
        if duplicate {
            return Err(PlanError::Duplicate);
        }

        if input.work.project != input.spec.project {
            return Err(PlanError::ContextMismatch);
        }
        check_assets(&steps, &assets)?;
        {
            let used: BTreeSet<_> = steps.values().map(PlannedStep::capability).collect();
            if !used.iter().all(|id| capabilities.contains_key(*id)) {
                return Err(PlanError::UnknownCapability);
            }
            capabilities.retain(|id, _| used.contains(id.as_str()));
        }
        check_dependencies(&steps)?;
        check_bindings(&steps, &assets, &capabilities)?;
        check_parameters(&steps, &capabilities)?;
        Ok(Self {
            format_version: input.format_version,
            work: input.work,
            spec: input.spec,
            recipe: input.recipe,
            assets,
            capabilities,
            steps: ordered_steps(steps)?,
        })
    }
}

fn check_assets(steps: &Steps, assets: &Assets) -> Result<(), PlanError> {
    let mut used = BTreeSet::new();
    for source in steps.values().flat_map(|step| step.bindings.values()) {
        if let PlannedSource::Asset { asset, revision } = source {
            if !matches!(assets.get(revision), Some((owner, _)) if owner == asset) {
                return Err(PlanError::ContextMismatch);
            }
            used.insert(*revision);
        }
    }
    if used.len() != assets.len() {
        return Err(PlanError::ContextMismatch);
    }
    Ok(())
}

fn check_dependencies(steps: &Steps) -> Result<(), PlanError> {
    for step in steps.values() {
        if step
            .dependencies
            .iter()
            .any(|id| *id == step.id || !steps.contains_key(id))
        {
            return Err(PlanError::InvalidDependency);
        }
        for source in step.bindings.values() {
            if let PlannedSource::Step { step: parent, .. } = source
                && step.dependencies.binary_search(parent).is_err()
            {
                return Err(PlanError::InvalidDependency);
            }
        }
    }
    Ok(())
}

fn check_bindings(steps: &Steps, assets: &Assets, catalog: &Catalog) -> Result<(), PlanError> {
    for step in steps.values() {
        let inputs = catalog[&step.capability].inputs();
        if inputs.len() != step.bindings.len() {
            return Err(PlanError::InvalidBinding);
        }
        for (name, source) in &step.bindings {
            let expected = inputs.get(name).ok_or(PlanError::InvalidBinding)?;
            let actual = match source {
                PlannedSource::Asset { revision, .. } => &assets[revision].1,
                PlannedSource::Step {
                    step: parent,
                    output,
                } => catalog[&steps[parent].capability]
                    .outputs
                    .get(output)
                    .ok_or(PlanError::InvalidBinding)?,
            };
            if actual != expected {
                return Err(PlanError::InvalidBinding);
            }
        }
    }
    Ok(())
}

fn check_parameters(steps: &Steps, catalog: &Catalog) -> Result<(), PlanError> {
    for step in steps.values() {
        let specs = catalog[&step.capability].parameters();
        if specs.len() != step.parameters.len() {
            return Err(PlanError::InvalidParameter);
        }
        for (name, value) in &step.parameters {
            match (specs.get(name), value) {
                (Some(ParameterSpec::Boolean), ParameterValue::Boolean(_)) => {}
                (Some(ParameterSpec::Integer { min, max }), ParameterValue::Integer(n))
                    if min <= n && n <= max => {}
                _ => return Err(PlanError::InvalidParameter),
            }
        }
    }
    Ok(())
}

// One adjacency entry per explicitly declared dependency, even if several
// ports read from the same parent. Only the current ready set selects order.
fn ordered_steps(mut steps: Steps) -> Result<Vec<PlannedStep>, PlanError> {
    let mut children = BTreeMap::<_, Vec<_>>::new();
    let mut incoming = BTreeMap::new();
    let mut ready = BTreeSet::new();
    for (&id, step) in &steps {
        if step.dependencies.is_empty() {
            ready.insert(id);
        }
        incoming.insert(id, step.dependencies.len());
        for &parent in &step.dependencies {
            children.entry(parent).or_default().push(id);
        }
    }
    let mut result = Vec::with_capacity(steps.len());
    while let Some(id) = ready.pop_first() {
        result.push(steps.remove(&id).ok_or(PlanError::InvalidDependency)?);
        if let Some(dependents) = children.remove(&id) {
            for child in dependents {
                let count = incoming
                    .get_mut(&child)
                    .ok_or(PlanError::InvalidDependency)?;
                *count = count.checked_sub(1).ok_or(PlanError::InvalidDependency)?;
                if *count == 0 {
                    ready.insert(child);
                }
            }
        }
    }
    if !steps.is_empty() {
        return Err(PlanError::Cycle);
    }
    Ok(result)
}
