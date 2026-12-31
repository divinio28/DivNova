//! `cargo run -p diagram-engine --example draw -- directory`: a diagram, then the same one with a mistake shown.

use diagram_engine::{
    introduce_mistake, layout, mermaid, statement, Class, ClassDiagram, ClassKind, Highlights, Relation, RelationKind,
};
use diagram_engine::{Attribute, Operation, Visibility};
use std::path::PathBuf;
use text_engine::Language;

fn main() -> std::io::Result<()> {
    let folder = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let class = |name: &str, kind, attributes: &[&str], operations: &[&str]| Class {
        name: name.into(),
        kind,
        attributes: attributes
            .iter()
            .map(|a| a.split_once(':').unwrap_or((a, "")))
            .map(|(n, t)| Attribute {
                visibility: Visibility::Private,
                name: n.into(),
                kind: t.into(),
            })
            .collect(),
        operations: operations
            .iter()
            .map(|&o| Operation {
                visibility: Visibility::Public,
                name: o.into(),
                parameters: vec![],
                returns: String::new(),
            })
            .collect(),
    };
    let link = |kind, from: &str, to: &str, a: &str, b: &str, label: &str| Relation {
        kind,
        from: from.into(),
        to: to.into(),
        from_multiplicity: a.parse().ok(),
        to_multiplicity: b.parse().ok(),
        label: label.into(),
    };
    let diagram = ClassDiagram {
        classes: vec![
            class("Personne", ClassKind::Abstract, &["nom:Texte"], &["sePresenter"]),
            class("Client", ClassKind::Class, &["numero:Entier"], &["commander"]),
            class("Vendeur", ClassKind::Class, &["salaire:Réel"], &[]),
            class("Commande", ClassKind::Class, &["date:Date", "total:Réel"], &["valider"]),
            class("LigneCommande", ClassKind::Class, &["quantite:Entier"], &[]),
            class("Produit", ClassKind::Class, &["libelle:Texte", "prix:Réel"], &[]),
            class("Payable", ClassKind::Interface, &[], &["payer"]),
        ],
        relations: vec![
            link(RelationKind::Inheritance, "Client", "Personne", "", "", ""),
            link(RelationKind::Inheritance, "Vendeur", "Personne", "", "", ""),
            link(RelationKind::Association, "Client", "Commande", "1", "*", "passe"),
            link(RelationKind::Composition, "Commande", "LigneCommande", "1", "1..*", ""),
            link(
                RelationKind::Association,
                "LigneCommande",
                "Produit",
                "*",
                "1",
                "concerne",
            ),
            link(RelationKind::Realization, "Commande", "Payable", "", "", ""),
            link(RelationKind::Association, "Vendeur", "Vendeur", "0..1", "*", "encadre"),
        ],
    };
    for language in [Language::French, Language::English] {
        println!("{}\n", statement(&diagram, language).join("\n"));
    }
    println!("{}", mermaid(&diagram));
    let scene = layout(&diagram).expect("a valid diagram");
    std::fs::write(folder.join("class-diagram.svg"), scene.to_svg(&Highlights::default()))?;
    let altered = introduce_mistake(&diagram, 3).expect("a mistake to plant");
    println!("Mistake: {:?}", altered.mistake);
    let shown = Highlights::new(&altered.diagram, &[altered.mistake]);
    let scene = layout(&altered.diagram).expect("a drawable diagram");
    std::fs::write(folder.join("class-diagram-corrected.svg"), scene.to_svg(&shown))
}
