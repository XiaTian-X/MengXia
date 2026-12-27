//! Public contract of the in-memory planner. All identities below are fixtures.

use PlanError::*;
use mengxia_domain::*;
use mengxia_types::Id;

fn id<T>(n: u16) -> Id<T> {
    let [hi, lo] = n.to_be_bytes();
    Id::from_bytes([0, 0, 0, 0, 0, 1, 0x70, 0, 0x80, 0, 0, 0, 0, 0, hi, lo]).unwrap()
}

fn asset(revision: u16) -> AssetFact<'static> {
    AssetFact {
        asset: id(107),
        revision: id(revision),
        kind: "video",
    }
}

fn external(revision: u16) -> BindingSource<'static> {
    BindingSource::Asset {
        asset: id(107),
        revision: id(revision),
    }
}

fn output(step: u16, name: &str) -> BindingSource<'_> {
    BindingSource::Step {
        step: id(step),
        output: name,
    }
}

fn step(n: u16, capability: &str) -> StepInput<'_> {
    StepInput {
        id: id(n),
        capability,
        dependencies: &[],
        bindings: &[],
        parameters: &[],
        has_provider_constraint: false,
    }
}

fn source(name: &str) -> CapabilityInput<'_> {
    CapabilityInput {
        id: name,
        inputs: &[],
        outputs: &[("o", "video")],
        parameters: &[],
    }
}

fn input<'a>(
    assets: &'a [AssetFact<'a>],
    catalog: &'a [CapabilityInput<'a>],
    steps: &'a [StepInput<'a>],
) -> PlanInput<'a> {
    PlanInput {
        format_version: 1,
        work: WorkFact {
            project: id(101),
            item: id(102),
            revision: id(103),
            sequence: 2,
        },
        spec: ProjectSpecFact {
            project: id(101),
            revision: id(104),
            sequence: 1,
        },
        recipe: RecipeFact {
            id: id(105),
            revision: id(106),
            sequence: 3,
        },
        assets,
        catalog,
        steps,
    }
}

fn reject(request: PlanInput<'_>, error: PlanError) {
    let expected = Err(error);
    assert_eq!(PlanCandidate::build(request), expected);
    let mut catalog = request.catalog.to_vec();
    let mut steps = request.steps.to_vec();
    let mut assets = request.assets.to_vec();
    catalog.reverse();
    steps.reverse();
    assets.reverse();
    assert_eq!(
        PlanCandidate::build(PlanInput {
            catalog: &catalog,
            steps: &steps,
            assets: &assets,
            ..request
        }),
        expected
    );
}

#[test]
fn validate_inputs() {
    let caps = [source("a.b@1")];
    let steps = [step(1, "a.b@1")];
    let valid = input(&[], &caps, &steps);
    let candidate = PlanCandidate::build(valid).unwrap();
    assert_eq!(candidate.format_version(), 1);
    assert_eq!(candidate.work(), valid.work);
    assert_eq!(candidate.spec(), valid.spec);
    assert_eq!(candidate.recipe(), valid.recipe);
    assert!(candidate.assets().is_empty());
    for format_version in [0, 2, u32::MAX] {
        reject(
            PlanInput {
                format_version,
                ..valid
            },
            InvalidShape,
        );
    }
    let mut changed = valid;
    changed.work.sequence = 0;
    reject(changed, InvalidShape);
    changed = valid;
    changed.spec.sequence = 0;
    reject(changed, InvalidShape);
    changed = valid;
    changed.recipe.sequence = 0;
    reject(changed, InvalidShape);
    changed = valid;
    changed.spec.project = id(109);
    reject(changed, ContextMismatch);
    changed.spec.project = valid.work.project;
    changed.work.sequence = u32::MAX;
    changed.spec.sequence = u32::MAX;
    changed.recipe.sequence = u32::MAX;
    // Distinct typed markers may use the same underlying UUID.
    changed.recipe.id = id(101);
    assert_ne!(PlanCandidate::build(changed).unwrap(), candidate);
    reject(input(&[], &[], &steps), InvalidShape);
    reject(input(&[], &caps, &[]), InvalidShape);
    reject(input(&[], &[caps[0]; 2], &steps), Duplicate);
    reject(input(&[], &caps, &[steps[0]; 2]), Duplicate);
    reject(input(&[], &[caps[0]; 65], &steps), LimitExceeded);
    reject(input(&[], &caps, &[steps[0]; 65]), LimitExceeded);
    reject(input(&[asset(1); 65], &caps, &steps), LimitExceeded);
    reject(input(&[asset(1); 2], &caps, &steps), Duplicate);
    reject(input(&[asset(1)], &caps, &steps), ContextMismatch);
    reject(input(&[], &caps, &[step(1, "a.b@2")]), UnknownCapability);
    reject(
        input(
            &[],
            &caps,
            &[StepInput {
                has_provider_constraint: true,
                ..steps[0]
            }],
        ),
        InvalidShape,
    );
    check_text_and_parameter_domains();
    check_local_counts();
    check_aggregate_counts();
    check_text_budget();
    check_error_precedence();
}

fn check_text_and_parameter_domains() {
    let check_cap =
        |name: &str| PlanCandidate::build(input(&[], &[source(name)], &[step(1, name)]));
    let max_id = format!(
        "{}.{}.{}.{}@1",
        "a".repeat(32),
        "b".repeat(32),
        "c".repeat(32),
        "d".repeat(27)
    );
    assert_eq!(max_id.len(), 128);
    for name in ["a.b@1", "a.b.c.d.e.f.g.h@4294967295", "a_1.b2@9", &max_id] {
        assert_eq!(check_cap(name).unwrap().steps()[0].capability(), name);
    }
    assert_eq!(check_cap(&format!("{max_id}0")), Err(LimitExceeded));
    for name in [
        "",
        "a@1",
        "a.b.c.d.e.f.g.h.i@1",
        ".a.b@1",
        "a..b@1",
        "a.b.@1",
        "a.b",
        "a.b@",
        "a.b@0",
        "a.b@01",
        "a.b@-1",
        "a.b@+1",
        "a.b@4294967296",
        "a.b@1@2",
        "a.b@1 ",
        " a.b@1",
        "a.b@１",
        "a.B@1",
        "_a.b@1",
        "1.b@1",
        "a.b-x@1",
        "a./b@1",
        "a.字@1",
        &format!("a.{}@1", "b".repeat(33)),
    ] {
        assert_eq!(check_cap(name), Err(InvalidShape));
    }
    let check = |name: &str, kind: &str, spec: ParameterSpec, value: ParameterValue| {
        // The same name may occur in all three independent namespaces.
        let cap = CapabilityInput {
            id: "a.b@1",
            inputs: &[(name, kind)],
            outputs: &[(name, kind)],
            parameters: &[(name, spec)],
        };
        let s = StepInput {
            bindings: &[(name, external(108))],
            parameters: &[(name, value)],
            ..step(1, cap.id)
        };
        PlanCandidate::build(input(&[AssetFact { kind, ..asset(108) }], &[cap], &[s]))
    };
    let flag = ParameterSpec::Boolean;
    let yes = ParameterValue::Boolean(true);
    let max_name = "x".repeat(32);
    let max_kind = "k".repeat(64);
    for (name, kind) in [("x", "k"), ("a_0", "video.a-b_0"), (&max_name, &max_kind)] {
        assert!(check(name, kind, flag, yes).is_ok());
    }
    for bad in ["", "a.b", "a-b", "A", "x ", "1", "_", "é"] {
        assert_eq!(check(bad, "v", flag, yes), Err(InvalidShape));
    }
    for bad in ["", "A", "_a", "a/b", "1a", "é", "v "] {
        assert_eq!(check("x", bad, flag, yes), Err(InvalidShape));
    }
    assert_eq!(check("x", &"v".repeat(65), flag, yes), Err(LimitExceeded));
    assert_eq!(check(&"é".repeat(17), "v", flag, yes), Err(LimitExceeded));
    let int = |min, max| ParameterSpec::Integer { min, max };
    let integer = ParameterValue::Integer;
    for n in [i64::MIN, 0, i64::MAX] {
        assert!(check("n", "v", int(i64::MIN, i64::MAX), integer(n)).is_ok());
        assert!(check("n", "v", int(n, n), integer(n)).is_ok());
    }
    for (spec, value, error) in [
        (int(1, 0), integer(0), InvalidShape),
        (ParameterSpec::Unsupported, yes, InvalidShape),
        (flag, ParameterValue::Unsupported, InvalidShape),
        (flag, integer(1), InvalidParameter),
        (int(0, 120), yes, InvalidParameter),
        (int(0, 120), integer(-1), InvalidParameter),
        (int(0, 120), integer(121), InvalidParameter),
    ] {
        assert_eq!(check("n", "v", spec, value), Err(error));
    }
}

fn check_local_counts() {
    let cap = source("a.b@1");
    let s = step(1, cap.id);
    let name = "x".repeat(33);
    let kind = "v".repeat(65);
    let desc = ("x", ParameterSpec::Boolean);
    let arg = ("x", ParameterValue::Boolean(false));
    let port = ("x", "v");
    let binding = ("x", output(1, "o"));
    // Every descriptor is checked, including the unused catalog entry.
    let other = source("a.b@2");
    macro_rules! reject_field {
        (descriptor, $field:ident, $value:expr, $error:expr) => {{
            let extra = CapabilityInput {
                $field: $value,
                ..other
            };
            reject(input(&[], &[cap, extra], &[s]), $error);
        }};
        (step, $field:ident, $value:expr, $error:expr) => {{
            let bad = StepInput {
                $field: $value,
                ..s
            };
            reject(input(&[], &[cap], &[bad]), $error);
        }};
    }
    reject_field!(descriptor, outputs, &[], InvalidShape);
    reject_field!(
        descriptor,
        parameters,
        &[("x", ParameterSpec::Unsupported)],
        InvalidShape
    );
    reject_field!(descriptor, inputs, &[port; 2], Duplicate);
    reject_field!(descriptor, outputs, &[port; 2], Duplicate);
    reject_field!(descriptor, parameters, &[desc; 2], Duplicate);
    reject_field!(descriptor, inputs, &[port; 17], LimitExceeded);
    reject_field!(descriptor, outputs, &[port; 17], LimitExceeded);
    reject_field!(descriptor, parameters, &[desc; 17], LimitExceeded);
    reject_field!(descriptor, inputs, &[(&name, "v")], LimitExceeded);
    reject_field!(descriptor, outputs, &[(&name, "v")], LimitExceeded);
    reject_field!(descriptor, parameters, &[(&name, desc.1)], LimitExceeded);
    reject_field!(descriptor, outputs, &[("x", &kind)], LimitExceeded);
    reject_field!(descriptor, inputs, &[("x", &kind)], LimitExceeded);
    reject_field!(step, dependencies, &[id(1); 2], Duplicate);
    reject_field!(step, bindings, &[binding; 2], Duplicate);
    reject_field!(step, parameters, &[arg; 2], Duplicate);
    reject_field!(step, dependencies, &[id(1); 17], LimitExceeded);
    reject_field!(step, bindings, &[binding; 17], LimitExceeded);
    reject_field!(step, parameters, &[arg; 17], LimitExceeded);
    reject_field!(step, bindings, &[(&name, binding.1)], LimitExceeded);
    reject_field!(step, bindings, &[("x", output(1, &name))], LimitExceeded);
    reject_field!(step, parameters, &[(&name, arg.1)], LimitExceeded);
    reject_field!(
        step,
        bindings,
        &[("x", output(1, "bad-name"))],
        InvalidShape
    );
    reject_field!(step, parameters, &[arg], InvalidParameter);
    reject_field!(step, dependencies, &[id(2)], InvalidDependency);
    reject_field!(step, dependencies, &[id(1)], InvalidDependency);
}

const NAMES: [&str; 16] = [
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p",
];

fn check_aggregate_counts() {
    // 64 descriptors with 16 entries in each namespace, 3,072 entries in all.
    let names: Vec<_> = (1..=64).map(|n| format!("a.b@{n}")).collect();
    let ports = NAMES.map(|name| (name, "video"));
    let specs = NAMES.map(|name| (name, ParameterSpec::Boolean));
    let args = NAMES.map(|name| (name, ParameterValue::Boolean(false)));
    let catalog: Vec<_> = names
        .iter()
        .map(|name| CapabilityInput {
            id: name,
            inputs: &ports,
            outputs: &ports,
            parameters: &specs,
        })
        .collect();
    let assets: Vec<_> = (1..=64).rev().map(asset).collect();
    let (groups, remainder) = assets.as_chunks::<16>();
    assert!(remainder.is_empty());
    let bindings: Vec<_> = groups
        .iter()
        .map(|group| {
            NAMES
                .into_iter()
                .zip(group)
                .map(|(name, fact)| {
                    (
                        name,
                        BindingSource::Asset {
                            asset: fact.asset,
                            revision: fact.revision,
                        },
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect();
    // Each of 32 steps uses 16 external bindings and 16 arguments.
    let mut steps: Vec<_> = (0..32)
        .map(|i| StepInput {
            bindings: &bindings[usize::from(i % 4)],
            parameters: &args,
            ..step(i + 1, "a.b@1")
        })
        .collect();
    let candidate = PlanCandidate::build(input(&assets, &catalog, &steps)).unwrap();
    assert_eq!(
        candidate.assets().keys().copied().collect::<Vec<_>>(),
        (1..=64).map(id).collect::<Vec<_>>()
    );
    assert_eq!(candidate.capabilities().len(), 1);
    assert_eq!(candidate.steps()[31].bindings().len(), 16);
    assert_eq!(candidate.steps()[31].parameters().len(), 16);
    let mut excessive = catalog.clone();
    let extra = [("x", ParameterSpec::Boolean); 17];
    excessive[63].parameters = &extra;
    reject(input(&assets, &excessive, &steps), LimitExceeded);
    let mut small = catalog.clone();
    small[1] = CapabilityInput {
        inputs: &ports[..1],
        parameters: &[],
        ..catalog[1]
    };
    steps.push(StepInput {
        bindings: &bindings[0][..1],
        ..step(33, small[1].id)
    });
    reject(input(&assets, &small, &steps), LimitExceeded);
    small[1] = CapabilityInput {
        inputs: &[],
        parameters: &specs[..1],
        ..catalog[1]
    };
    steps[32] = StepInput {
        parameters: &args[..1],
        ..step(33, small[1].id)
    };
    reject(input(&assets, &small, &steps), LimitExceeded);

    // Independent edge budget, including pure ordering edges with no binding.
    let deps: Vec<_> = (1..=16).rev().map(id).collect();
    let mut graph: Vec<_> = (1..=64).map(|n| step(n, "a.b@1")).collect();
    for vertex in &mut graph[32..] {
        vertex.dependencies = &deps;
    }
    let source = [source("a.b@1")];
    let plan = PlanCandidate::build(input(&[], &source, &graph)).unwrap();
    assert_eq!(
        plan.steps()
            .iter()
            .map(|s| s.dependencies().len())
            .sum::<usize>(),
        512
    );
    graph[16].dependencies = &deps[..1];
    reject(input(&[], &source, &graph), LimitExceeded);
}

fn check_text_budget() {
    // The used descriptor, two steps and one asset occupy 10 + 7 + 8 + 1 bytes.
    // Each unused descriptor adds 6 + 16*(1+64), except the final filler.
    let used = CapabilityInput {
        id: "a.b@1",
        inputs: &[("x", "k")],
        outputs: &[("o", "k")],
        parameters: &[("p", ParameterSpec::Boolean)],
    };
    let args = [("p", ParameterValue::Boolean(true))];
    let steps = [
        StepInput {
            bindings: &[("x", external(1))],
            parameters: &args,
            ..step(1, used.id)
        },
        StepInput {
            dependencies: &[id(1)],
            bindings: &[("x", output(1, "o"))],
            parameters: &args,
            ..step(2, used.id)
        },
    ];
    let assets = [AssetFact {
        kind: "k",
        ..asset(1)
    }];
    let plain = PlanCandidate::build(input(&assets, &[used], &steps)).unwrap();
    let kind = "v".repeat(64);
    let ports = NAMES.map(|name| (name, kind.as_str()));
    let names: Vec<_> = (10..=71).map(|n| format!("a.b@{n}")).collect();
    for (name, last, bytes) in [
        ("a.b@9", "k", 65_535),
        ("a.b@99", "k", 65_536),
        ("a.b@99", "kk", 65_537),
    ] {
        let mut filler = ports[..10].to_vec();
        filler.push(("k", last));
        let mut catalog: Vec<_> = names
            .iter()
            .map(|name| CapabilityInput {
                outputs: &ports,
                ..source(name)
            })
            .collect();
        assert_eq!(
            26 + catalog.len() * (6 + 16 * 65) + name.len() + 10 * 65 + 1 + last.len(),
            bytes
        );
        catalog.push(used);
        catalog.push(CapabilityInput {
            outputs: &filler,
            ..source(name)
        });
        let request = input(&assets, &catalog, &steps);
        if bytes > 65_536 {
            reject(request, LimitExceeded);
        } else {
            assert_eq!(PlanCandidate::build(request).unwrap(), plain);
        }
    }
}

fn check_error_precedence() {
    let source = source("a.b@1");
    let sink = CapabilityInput {
        id: "a.b@2",
        inputs: &[("x", "video")],
        parameters: &[("ok", ParameterSpec::Boolean)],
        ..source
    };
    let catalog = [source, sink];
    let name = "x".repeat(33);
    let wrong_binding = StepInput {
        bindings: &[("x", output(1, "absent"))],
        dependencies: &[id(1)],
        ..step(2, sink.id)
    };
    let unknown = step(3, "private.canary@3");
    let bad_edge = StepInput {
        dependencies: &[id(17)],
        ..step(4, source.id)
    };
    let cycle = StepInput {
        dependencies: &[id(2)],
        ..step(1, source.id)
    };
    let bad_parameter = StepInput {
        bindings: &[("x", output(1, "o"))],
        ..wrong_binding
    };
    let valid = StepInput {
        parameters: &[("ok", ParameterValue::Boolean(true))],
        ..bad_parameter
    };
    // Pair adjacent failure classes, then run every case with the arrays reversed.
    reject(
        input(
            &[],
            &catalog,
            &[
                step(1, "bad"),
                StepInput {
                    parameters: &[(&name, ParameterValue::Boolean(true))],
                    ..valid
                },
            ],
        ),
        LimitExceeded,
    );
    reject(input(&[], &catalog, &[step(1, "bad"), cycle]), InvalidShape);
    reject(input(&[asset(108)], &catalog, &[cycle, cycle]), Duplicate);
    reject(input(&[asset(108)], &catalog, &[unknown]), ContextMismatch);
    reject(
        input(&[], &catalog, &[bad_edge, unknown]),
        UnknownCapability,
    );
    reject(
        input(&[], &catalog, &[bad_edge, wrong_binding, cycle]),
        InvalidDependency,
    );
    reject(
        input(&[], &catalog, &[wrong_binding, cycle]),
        InvalidBinding,
    );
    reject(
        input(&[], &catalog, &[bad_parameter, cycle]),
        InvalidParameter,
    );
    reject(input(&[], &catalog, &[valid, cycle]), Cycle);
    let error = PlanCandidate::build(input(&[], &catalog, &[unknown])).unwrap_err();
    assert!(!format!("{error:?}").contains("canary"));
    assert!(!error.to_string().contains("canary"));
}

fn orders() -> Vec<[usize; 4]> {
    let mut orders = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                if a != b && a != c && b != c {
                    orders.push([a, b, c, 6 - a - b - c]);
                }
            }
        }
    }
    assert_eq!(orders.len(), 24);
    orders
}

fn order(plan: &PlanCandidate) -> Vec<Id<RecipeStep>> {
    plan.steps().iter().map(PlannedStep::id).collect()
}

#[test]
fn deterministic_graph() {
    let preview = CapabilityInput {
        id: "media.preview@1",
        inputs: &[("src", "video")],
        outputs: &[("frame", "image")],
        parameters: &[("at", ParameterSpec::Integer { min: 0, max: 120 })],
    };
    let compare = CapabilityInput {
        id: "media.compare@1",
        inputs: &[("left", "image"), ("right", "image")],
        outputs: &[("sheet", "image")],
        parameters: &[("labels", ParameterSpec::Boolean)],
    };
    let copy = CapabilityInput {
        id: "media.copy@1",
        inputs: &[("src", "image")],
        parameters: &[],
        ..preview
    };
    let catalog = [preview, compare, copy];
    let assets = [asset(108)];
    let first = StepInput {
        bindings: &[("src", external(108))],
        parameters: &[("at", ParameterValue::Integer(0))],
        ..step(10, preview.id)
    };
    let second = StepInput {
        dependencies: &[id(10)],
        bindings: &[("src", output(10, "frame"))],
        ..step(20, copy.id)
    };
    let third = StepInput {
        id: id(30),
        parameters: &[("at", ParameterValue::Integer(120))],
        ..first
    };
    let fourth = StepInput {
        dependencies: &[id(30), id(20)],
        bindings: &[
            ("right", output(30, "frame")),
            ("left", output(20, "frame")),
        ],
        parameters: &[("labels", ParameterValue::Boolean(true))],
        ..step(40, compare.id)
    };
    let steps = [fourth, third, second, first];
    let request = input(&assets, &catalog, &steps);
    let plan = PlanCandidate::build(request).unwrap();
    assert_eq!(order(&plan), [10, 20, 30, 40].map(id));
    assert_eq!(plan.steps()[3].dependencies(), &[id(20), id(30)]);
    assert_eq!(
        plan.steps()[3].bindings()["left"],
        PlannedSource::Step {
            step: id(20),
            output: "frame".into()
        }
    );
    assert_eq!(plan.capabilities().len(), 3);
    assert_eq!(
        plan.capabilities()[compare.id].inputs()["left"].as_str(),
        "image"
    );
    assert_eq!(
        plan.capabilities()[copy.id].outputs()["frame"].as_str(),
        "image"
    );
    assert_eq!(
        plan.capabilities()[preview.id].parameters()["at"],
        preview.parameters[0].1
    );
    assert_eq!(PlanCandidate::build(request).unwrap(), plan);

    let reversed = CapabilityInput {
        inputs: &[compare.inputs[1], compare.inputs[0]],
        ..compare
    };
    let flipped_fourth = StepInput {
        dependencies: &[id(20), id(30)],
        bindings: &[fourth.bindings[1], fourth.bindings[0]],
        ..fourth
    };
    let flipped = [flipped_fourth, third, second, first];
    for permutation in orders() {
        let shuffled = permutation.map(|i| flipped[i]);
        assert_eq!(
            PlanCandidate::build(input(&assets, &[copy, reversed, preview], &shuffled)).unwrap(),
            plan
        );
    }
    let shared = StepInput {
        dependencies: &[id(30)],
        bindings: &[
            ("right", output(30, "frame")),
            ("left", output(30, "frame")),
        ],
        ..fourth
    };
    let shared_plan =
        PlanCandidate::build(input(&assets, &catalog, &[first, second, third, shared])).unwrap();
    assert_eq!(shared_plan.steps()[3].dependencies(), &[id(30)]);

    // Mutate one field of the reference graph at a time.
    let wrong_owner = BindingSource::Asset {
        asset: id(109),
        revision: id(108),
    };
    macro_rules! reject_step {
        ($i:expr, $field:ident, $value:expr, $error:expr) => {{
            let replacement = StepInput {
                $field: $value,
                ..steps[$i]
            };
            let mut changed = steps;
            changed[$i] = replacement;
            reject(input(&assets, &catalog, &changed), $error);
        }};
    }
    // The input is reverse-ordered. Index 3 is step 10, index 0 is step 40.
    reject_step!(3, bindings, &[("src", wrong_owner)], ContextMismatch);
    reject_step!(3, bindings, &[("src", external(109))], ContextMismatch);
    reject_step!(3, capability, "media.preview@2", UnknownCapability);
    reject_step!(3, dependencies, &[id(40)], Cycle);
    reject_step!(
        3,
        parameters,
        &[("other", ParameterValue::Integer(1))],
        InvalidParameter
    );
    reject_step!(
        3,
        parameters,
        &[("at", ParameterValue::Integer(121))],
        InvalidParameter
    );
    reject_step!(
        3,
        parameters,
        &[("at", ParameterValue::Boolean(true))],
        InvalidParameter
    );
    reject_step!(3, parameters, &[], InvalidParameter);
    reject_step!(3, bindings, &[], InvalidBinding);
    reject_step!(3, bindings, &[("other", external(108))], InvalidBinding);
    reject_step!(0, dependencies, &[id(20), id(30), id(30)], Duplicate);
    reject_step!(0, dependencies, &[id(20)], InvalidDependency);
    reject_step!(
        0,
        bindings,
        &[("right", output(30, "sheet")), fourth.bindings[1]],
        InvalidBinding
    );
    reject_step!(
        0,
        bindings,
        &[("right", output(10, "frame")), fourth.bindings[1]],
        InvalidDependency
    );
    reject_step!(
        0,
        parameters,
        &[("labels", ParameterValue::Integer(1))],
        InvalidParameter
    );
    let wrong_output = CapabilityInput {
        outputs: &[("frame", "video")],
        ..preview
    };
    reject(
        input(&assets, &[wrong_output, compare, copy], &steps),
        InvalidBinding,
    );
    reject(
        input(
            &[AssetFact {
                kind: "image",
                ..asset(108)
            }],
            &catalog,
            &steps,
        ),
        InvalidBinding,
    );
    three_previews(preview);
    check_canonical_sets();
    check_long_chain();
    check_small_graphs();
}

fn three_previews(preview: CapabilityInput<'_>) {
    let mut name = preview.id.to_owned();
    let mut args = [0, 60, 120].map(|n| [("at", ParameterValue::Integer(n))]);
    let mut facts = [asset(108)];
    let bindings = [("src", external(108))];
    let steps = [3u16, 2, 1].map(|n| StepInput {
        parameters: &args[usize::from(n - 1)],
        bindings: &bindings,
        ..step(n, &name)
    });
    let plan = PlanCandidate::build(input(&facts, &[preview], &steps)).unwrap();
    name.clear();
    args.fill([("changed", ParameterValue::Unsupported)]);
    facts[0].kind = "changed";
    assert_ne!(facts[0].kind, plan.assets()[&id(108)].1.as_str());
    assert_eq!(
        plan.assets()[&id(108)],
        (id(107), ContentKind::new("video").unwrap())
    );
    assert_eq!(plan.capabilities().len(), 1);
    assert_eq!(order(&plan), [1, 2, 3].map(id));
    for (step, at) in plan.steps().iter().zip([0, 60, 120]) {
        assert_eq!(step.capability(), "media.preview@1");
        assert_eq!(step.parameters()["at"], ParameterValue::Integer(at));
        assert_eq!(
            step.bindings()["src"],
            PlannedSource::Asset {
                asset: id(107),
                revision: id(108)
            }
        );
    }
    fn assert_snapshot<T: Send + Sync + 'static>(_: &T) {}
    assert_snapshot(&plan);
    let step = &plan.steps()[2];
    let capability = &plan.capabilities()[step.capability()];
    for (debug, name) in [
        (format!("{plan:?}"), "PlanCandidate"),
        (format!("{:?}", plan.work()), "WorkFact"),
        (format!("{:?}", plan.spec()), "ProjectSpecFact"),
        (format!("{:?}", plan.recipe()), "RecipeFact"),
        (format!("{step:?}"), "PlannedStep"),
        (format!("{capability:?}"), "PlannedCapability"),
        (format!("{:?}", step.bindings()["src"]), "PlannedSource"),
        (format!("{:?}", step.parameters()["at"]), "ParameterValue"),
        (
            format!("{:?}", capability.parameters()["at"]),
            "ParameterSpec",
        ),
    ] {
        assert_eq!(debug, format!("{name} {{ .. }}"));
    }
}

fn check_canonical_sets() {
    let ports = [("z", "video"), ("a", "video")];
    let specs = ports.map(|(key, _)| (key, ParameterSpec::Boolean));
    let args = ports.map(|(key, _)| (key, ParameterValue::Boolean(key == "a")));
    let bindings = [("z", external(256)), ("a", external(255))];
    let descriptor = CapabilityInput {
        id: "media.copy@2",
        inputs: &ports,
        outputs: &ports,
        parameters: &specs,
    };
    let other = "media.copy@10";
    let s = StepInput {
        bindings: &bindings,
        parameters: &args,
        ..step(256, descriptor.id)
    };
    let older = step(255, other);
    let plan = PlanCandidate::build(input(
        &[asset(256), asset(255)],
        &[descriptor, source(other)],
        &[s, older],
    ))
    .unwrap();
    assert_eq!(order(&plan), [255, 256].map(id));
    assert_eq!(
        plan.capabilities()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        [other, descriptor.id]
    );
    let flipped = CapabilityInput {
        inputs: &[ports[1], ports[0]],
        outputs: &[ports[1], ports[0]],
        parameters: &[specs[1], specs[0]],
        ..descriptor
    };
    let reversed = StepInput {
        bindings: &[bindings[1], bindings[0]],
        parameters: &[args[1], args[0]],
        ..s
    };
    assert_eq!(
        PlanCandidate::build(input(
            &[asset(255), asset(256)],
            &[source(other), flipped],
            &[older, reversed]
        ))
        .unwrap(),
        plan
    );
}

fn check_long_chain() {
    let previous: Vec<_> = (1..=63).map(id).collect();
    let mut steps: Vec<_> = (1..=64).map(|n| step(n, "a.b@1")).collect();
    for (s, dep) in steps[1..].iter_mut().zip(&previous) {
        s.dependencies = std::slice::from_ref(dep);
    }
    steps.reverse();
    let catalog = [source("a.b@1")];
    let plan = PlanCandidate::build(input(&[], &catalog, &steps)).unwrap();
    assert_eq!(order(&plan), (1..=64).map(id).collect::<Vec<_>>());
    let last = [id(64)];
    steps[63].dependencies = &last;
    reject(input(&[], &catalog, &steps), Cycle);
}

fn check_small_graphs() {
    // Independently enumerate all 2^12 loop-free directed four-vertex graphs,
    // including diamonds and disjoint cycles. The first valid permutation is
    // the lexicographically least topological order.
    let permutations = orders();
    let catalog = [source("a.b@1")];
    let ids = [1, 2, 3, 4].map(id);
    for mask in 0..4096 {
        let mut bit = 1;
        let mut deps: [Vec<_>; 4] = std::array::from_fn(|_| Vec::new());
        for (target, incoming) in deps.iter_mut().enumerate() {
            for (index, &dependency) in ids.iter().enumerate() {
                if index != target {
                    if mask & bit != 0 {
                        incoming.push(dependency);
                    }
                    bit <<= 1;
                }
            }
        }
        let expected = permutations.iter().find(|sequence| {
            sequence.iter().enumerate().all(|(pos, &target)| {
                deps[target]
                    .iter()
                    .all(|dep| sequence[..pos].iter().any(|&i| ids[i] == *dep))
            })
        });
        let steps = [3, 2, 1, 0].map(|i| StepInput {
            dependencies: &deps[i],
            ..step(i as u16 + 1, "a.b@1")
        });
        let result = PlanCandidate::build(input(&[], &catalog, &steps));
        if let Some(sequence) = expected {
            assert_eq!(order(&result.unwrap()), sequence.map(|i| ids[i]), "{mask}");
        } else {
            assert_eq!(result, Err(Cycle), "{mask}");
        }
    }
}
