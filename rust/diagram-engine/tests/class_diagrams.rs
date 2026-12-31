//! Drawings are checked by geometry: every rule below is one that a reader would notice.

use diagram_engine::{
    compare, introduce_mistake, layout, mermaid, statement, validate, Attribute, Class, ClassDiagram, ClassKind,
    Difference, Highlights, LayoutError, Multiplicity, Operation, Parameter, Problem, Relation, RelationKind, Scene,
    Visibility,
};
use text_engine::Language;
use RelationKind::*;

fn class(name: &str, kind: ClassKind, attributes: &[(&str, &str)], operations: &[&str]) -> Class {
    let attribute = |&(name, kind): &(&str, &str)| Attribute {
        visibility: Visibility::Private,
        name: name.into(),
        kind: kind.into(),
    };
    let operation = |name: &&str| Operation {
        visibility: Visibility::Public,
        name: (*name).into(),
        parameters: vec![],
        returns: String::new(),
    };
    Class {
        name: name.into(),
        kind,
        attributes: attributes.iter().map(attribute).collect(),
        operations: operations.iter().map(operation).collect(),
    }
}

fn link(kind: RelationKind, from: &str, to: &str, numbers: &str, label: &str) -> Relation {
    let (a, b) = numbers.split_once(' ').unwrap_or(("", ""));
    Relation {
        kind,
        from: from.into(),
        to: to.into(),
        from_multiplicity: a.parse().ok(),
        to_multiplicity: b.parse().ok(),
        label: label.into(),
    }
}

/// A shop, with every kind of relation and a relation from a class to itself.
fn shop() -> ClassDiagram {
    let mut diagram = ClassDiagram {
        classes: vec![
            class("Personne", ClassKind::Abstract, &[("nom", "Texte")], &["sePresenter"]),
            class("Client", ClassKind::Class, &[("numero", "Entier")], &["commander"]),
            class("Vendeur", ClassKind::Class, &[("salaire", "Réel")], &[]),
            class(
                "Commande",
                ClassKind::Class,
                &[("date", "Date"), ("total", "Réel")],
                &["valider"],
            ),
            class("LigneCommande", ClassKind::Class, &[("quantite", "Entier")], &[]),
            class(
                "Produit",
                ClassKind::Class,
                &[("libelle", "Texte"), ("prix", "Réel")],
                &[],
            ),
            class("Catalogue", ClassKind::Class, &[], &["chercher"]),
            class("Payable", ClassKind::Interface, &[], &["payer"]),
            class("Facturier", ClassKind::Class, &[], &["editer"]),
        ],
        relations: vec![
            link(Inheritance, "Client", "Personne", "", ""),
            link(Inheritance, "Vendeur", "Personne", "", ""),
            link(Association, "Client", "Commande", "1 *", "passe"),
            link(Composition, "Commande", "LigneCommande", "1 1..*", ""),
            link(Association, "LigneCommande", "Produit", "* 1", "concerne"),
            link(Aggregation, "Catalogue", "Produit", "* *", ""),
            link(Realization, "Commande", "Payable", "", ""),
            link(Dependency, "Facturier", "Commande", "", "lit"),
            link(Association, "Vendeur", "Vendeur", "0..1 *", "encadre"),
        ],
    };
    diagram.classes[6].operations[0].parameters.push(Parameter {
        name: "mot".into(),
        kind: "Texte".into(),
    });
    diagram
}

/// What a reader would call a faulty drawing.
fn assert_readable(diagram: &ClassDiagram, scene: &Scene) {
    assert_eq!(scene.shapes.len(), diagram.classes.len());
    assert_eq!(scene.wires.len(), diagram.relations.len());
    for (i, a) in scene.shapes.iter().enumerate() {
        assert!(a.rect.x >= 0.0 && a.rect.y >= 0.0);
        assert!(a.rect.x + a.rect.width <= scene.width && a.rect.y + a.rect.height <= scene.height);
        for b in &scene.shapes[i + 1..] {
            assert!(!a.rect.overlaps(&b.rect), "two classes overlap");
        }
    }
    for wire in &scene.wires {
        for s in wire.points.windows(2) {
            assert!(
                !scene.shapes.iter().any(|b| b.rect.crossed_by(s[0], s[1])),
                "a relation crosses a class"
            );
        }
        // Both ends touch the right classes.
        let r = &diagram.relations[wire.relation];
        for (name, end) in [(&r.from, wire.points[0]), (&r.to, wire.points[wire.points.len() - 1])] {
            let b = scene.shapes[diagram.index(name).unwrap()].rect;
            let near = |v: f32, low: f32, size: f32| v >= low - 0.6 && v <= low + size + 0.6;
            assert!(
                near(end.x, b.x, b.width) && near(end.y, b.y, b.height),
                "{name} is not reached"
            );
        }
    }
    for (i, a) in scene.labels.iter().enumerate() {
        assert!(
            !scene.labels[i + 1..].iter().any(|b| a.rect.overlaps(&b.rect)),
            "{:?} covers a text",
            a.text
        );
        if a.relation.is_some() {
            assert!(
                !scene.shapes.iter().any(|b| b.rect.overlaps(&a.rect)),
                "{:?} covers a class",
                a.text
            );
        } else {
            let inside =
                |b: &diagram_engine::Shape| a.rect.x >= b.rect.x && a.rect.x + a.rect.width <= b.rect.x + b.rect.width;
            assert!(scene.shapes.iter().any(inside), "{:?} sticks out", a.text);
        }
    }
}

#[test]
fn a_complete_diagram_is_valid_and_readable() {
    let diagram = shop();
    assert_eq!(validate(&diagram), []);
    let scene = layout(&diagram).unwrap();
    assert_readable(&diagram, &scene);
    let texts: Vec<&str> = scene.labels.iter().map(|l| l.text.as_str()).collect();
    for expected in [
        "Personne",
        "«interface»",
        "- total : Réel",
        "+ chercher(mot : Texte)",
        "1..*",
        "passe",
        "encadre",
    ] {
        assert!(texts.contains(&expected), "{expected} is not drawn");
    }
    // Parents above children, wholes above parts.
    let top = |name: &str| scene.shapes[diagram.index(name).unwrap()].rect.y;
    assert!(
        top("Personne") < top("Client") && top("Commande") < top("LigneCommande") && top("Payable") < top("Commande")
    );
}

#[test]
fn many_generated_diagrams_stay_readable() {
    let mut state = 7u64;
    let mut below = |n: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize % n
    };
    let (mut drawn, mut refused) = (0, 0);
    for _ in 0..400 {
        let count = 1 + below(12);
        let classes: Vec<Class> = (0..count)
            .map(|i| {
                let attributes: Vec<(String, &str)> =
                    (0..below(4)).map(|k| (format!("attribut{k}"), "Texte")).collect();
                let attributes: Vec<(&str, &str)> = attributes.iter().map(|(a, b)| (a.as_str(), *b)).collect();
                class(
                    &format!("{}{i}", ["A", "Classe", "UnNomPlutotLong"][below(3)]),
                    ClassKind::Class,
                    &attributes,
                    &[],
                )
            })
            .collect();
        let relations = (0..below(count * 3 / 2 + 1))
            .map(|_| {
                let kind = [Association, Aggregation, Composition, Inheritance, Dependency][below(5)];
                let numbers = if kind.links_instances() {
                    ["1 *", "1 0..1", "0..1 1..*"][below(3)]
                } else {
                    ""
                };
                let (from, to) = (&classes[below(count)].name, &classes[below(count)].name);
                link(kind, from, to, numbers, ["", "utilise", "contient"][below(3)])
            })
            .collect();
        let diagram = ClassDiagram { classes, relations };
        match layout(&diagram) {
            Ok(scene) => {
                assert_readable(&diagram, &scene);
                drawn += 1;
            }
            Err(LayoutError::Invalid(problems)) => assert_eq!(problems, validate(&diagram)),
            Err(error) => {
                assert_eq!(error, LayoutError::Crowded);
                refused += 1;
            }
        }
    }
    println!("{drawn} drawn, {refused} refused because texts would overlap");
    assert!(drawn > 150 && refused * 20 < drawn, "{drawn} drawn, {refused} refused");
}

#[test]
fn broken_rules_are_named_and_never_drawn() {
    let broken = |change: &dyn Fn(&mut ClassDiagram)| {
        let mut diagram = shop();
        change(&mut diagram);
        let problems = validate(&diagram);
        assert_eq!(layout(&diagram), Err(LayoutError::Invalid(problems.clone())));
        problems
    };
    assert_eq!(validate(&ClassDiagram::default()), [Problem::Empty]);
    assert_eq!(
        broken(&|d| d.relations.push(link(Inheritance, "Personne", "Client", "", "")))[0],
        Problem::InheritanceCycle(vec!["Personne".into(), "Client".into()])
    );
    assert_eq!(
        broken(&|d| d.relations[2].to = "Inconnue".into())[0],
        Problem::UnknownClass {
            relation: 2,
            name: "Inconnue".into()
        }
    );
    assert_eq!(
        broken(&|d| d.relations[6].to = "Produit".into()),
        [Problem::RealizationWithoutInterface(6)]
    );
    assert_eq!(
        broken(&|d| d.relations[0].to = "Payable".into()),
        [Problem::InheritanceBetweenKinds(0)]
    );
    assert_eq!(
        broken(&|d| d.relations[3].from_multiplicity = "*".parse().ok()),
        [Problem::SharedComposition(3)]
    );
    assert_eq!(
        broken(&|d| d.relations[2].to_multiplicity = Some(Multiplicity { min: 3, max: Some(1) })),
        [Problem::ImpossibleMultiplicity(2)]
    );
    assert_eq!(
        broken(&|d| d.relations[0].to_multiplicity = "1".parse().ok()),
        [Problem::MultiplicityWithoutInstances(0)]
    );
    assert_eq!(
        broken(&|d| d.relations.push(link(Association, "Commande", "Client", "", "passe"))),
        [Problem::DuplicateRelation(9)]
    );
    assert_eq!(
        broken(&|d| d.classes[1].name = "Personne".into())[0],
        Problem::DuplicateClass("Personne".into())
    );
    assert_eq!(
        broken(&|d| d.classes[7].attributes = d.classes[0].attributes.clone()),
        [Problem::InterfaceWithAttributes("Payable".into())]
    );
    assert_eq!(
        broken(&|d| d.classes[1].attributes[0].name = "a\nb".into()),
        [Problem::InvalidName("a\nb".into())]
    );
    // A folder holds folders, but not always one more.
    let mut folder = ClassDiagram {
        classes: vec![class("Dossier", ClassKind::Class, &[], &[])],
        relations: vec![link(Composition, "Dossier", "Dossier", "0..1 *", "")],
    };
    assert_eq!(validate(&folder), []);
    folder.relations[0].to_multiplicity = "1..*".parse().ok();
    assert_eq!(validate(&folder), [Problem::EndlessComposition(vec!["Dossier".into()])]);
}

#[test]
fn multiplicities_are_read_and_written() {
    for (text, written) in [
        ("1", "1"),
        ("*", "*"),
        ("0..*", "*"),
        ("0..1", "0..1"),
        ("1..*", "1..*"),
        ("2..5", "2..5"),
        ("3..3", "3"),
    ] {
        assert_eq!(text.parse::<Multiplicity>().unwrap().to_string(), written);
    }
    for wrong in ["", "x", "1..", "-1", "1...2"] {
        assert!(wrong.parse::<Multiplicity>().is_err(), "{wrong}");
    }
}

#[test]
fn a_right_answer_may_look_different() {
    let expected = shop();
    let mut answer = shop();
    answer.classes.reverse();
    answer.relations.reverse();
    let renamed = answer.classes.iter_mut().find(|c| c.name == "Produit").unwrap();
    renamed.name = "PRODUIT".into();
    renamed.attributes[0].name = "libellé".into();
    for r in &mut answer.relations {
        for end in [&mut r.from, &mut r.to] {
            if end == "Produit" {
                *end = "PRODUIT".into();
            }
        }
        // Client–Commande reads the same as Commande–Client.
        if r.label == "passe" {
            std::mem::swap(&mut r.from, &mut r.to);
            std::mem::swap(&mut r.from_multiplicity, &mut r.to_multiplicity);
        }
    }
    assert_eq!(compare(&expected, &answer), []);
}

#[test]
fn each_mistake_is_explained_once() {
    let expected = shop();
    let check = |change: &dyn Fn(&mut ClassDiagram), wanted: &[Difference]| {
        let mut answer = shop();
        change(&mut answer);
        assert_eq!(compare(&expected, &answer), wanted);
    };
    let r = &expected.relations;
    check(
        &|d| (d.relations[0].from, d.relations[0].to) = ("Personne".into(), "Client".into()),
        &[Difference::ReversedRelation(r[0].clone())],
    );
    check(
        &|d| d.relations[3].kind = Aggregation,
        &[Difference::WrongRelationKind {
            expected: r[3].clone(),
            found: Relation {
                kind: Aggregation,
                ..r[3].clone()
            },
        }],
    );
    check(
        &|d| d.relations[3].to_multiplicity = "1".parse().ok(),
        &[Difference::WrongMultiplicity {
            expected: r[3].clone(),
            near: "LigneCommande".into(),
            found: "1".parse().ok(),
        }],
    );
    check(
        &|d| drop(d.relations.remove(5)),
        &[Difference::MissingRelation(r[5].clone())],
    );
    check(
        &|d| drop(d.classes[3].attributes.remove(0)),
        &[Difference::MissingMember {
            class: "Commande".into(),
            member: "date".into(),
        }],
    );
    check(
        &|d| d.classes[7].kind = ClassKind::Class,
        &[Difference::WrongClassKind {
            class: "Payable".into(),
            expected: ClassKind::Interface,
            found: ClassKind::Class,
        }],
    );
    check(
        &|d| d.classes.push(class("Stock", ClassKind::Class, &[], &[])),
        &[Difference::ExtraClass("Stock".into())],
    );
}

#[test]
fn planted_mistakes_are_always_found_and_shown() {
    let diagram = shop();
    let mut kinds = std::collections::HashSet::new();
    for seed in 0..60 {
        let altered = introduce_mistake(&diagram, seed).expect("this diagram has much to change");
        assert_eq!(
            compare(&diagram, &altered.diagram),
            std::slice::from_ref(&altered.mistake)
        );
        let scene = layout(&altered.diagram).unwrap();
        assert_readable(&altered.diagram, &scene);
        let shown = Highlights::new(&altered.diagram, std::slice::from_ref(&altered.mistake));
        assert_eq!(shown.classes.len() + shown.relations.len(), 1, "{:?}", altered.mistake);
        assert!(scene.to_svg(&shown).contains("#b91c1c"));
        kinds.insert(std::mem::discriminant(&altered.mistake));
    }
    assert!(kinds.len() >= 4, "only {} kinds of mistakes", kinds.len());
}

#[test]
fn the_statement_names_everything_that_is_corrected_in_both_languages() {
    let diagram = shop();
    let expected = [
        (
            Language::French,
            [
                "La classe Commande est composée de LigneCommande",
                "Une instance de Commande est liée à au moins une instance de LigneCommande.",
                "Une instance de LigneCommande est liée à exactement une instance de Commande.",
            ],
        ),
        (
            Language::English,
            [
                "The class Commande is composed of LigneCommande",
                "One instance of Commande is linked to at least one instance of LigneCommande.",
                "One instance of LigneCommande is linked to exactly one instance of Commande.",
            ],
        ),
    ];
    for (language, sentences) in expected {
        let lines = statement(&diagram, language);
        assert_eq!(lines.len(), diagram.classes.len() + diagram.relations.len());
        let text = lines.join("\n");
        for c in &diagram.classes {
            assert!(text.contains(&c.name));
            let (attributes, operations) = (&c.attributes, &c.operations);
            assert!(
                attributes.iter().all(|a| text.contains(&a.name)) && operations.iter().all(|o| text.contains(&o.name))
            );
        }
        assert!(sentences.iter().all(|s| text.contains(s)), "{text}");
    }
}

#[test]
fn export_keeps_the_meaning() {
    let text = mermaid(&shop());
    assert!(text.starts_with("classDiagram\n"));
    assert!(text.contains("C1 --|> C0") && text.contains("C3 \"1\" *-- \"1..*\" C4") && text.contains("C3 ..|> C7"));
    let mut odd = shop();
    odd.classes[0].name = "L'élève".into();
    odd.relations.retain(|r| r.to != "Personne");
    let svg = layout(&odd).unwrap().to_svg(&Highlights::default());
    assert!(svg.contains("L'élève") && svg.ends_with("</svg>"));
}
