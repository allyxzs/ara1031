use ara1031::grafico::grafico_svg;
use ara1031::nucleo::{entrada_demo, orientar, Entrada};
use ara1031::pagina::PAGINA_HTML;

#[test]
fn demo_trail_sorted_with_five_stops() {
    let res = orientar(&entrada_demo()).unwrap();
    assert_eq!(res.actions.len(), 5);
    for w in res.actions.windows(2) {
        assert!(w[0].priority >= w[1].priority);
    }
    assert!(res.to_json().contains("\"topAction\""));
}

#[test]
fn goal_boosts_matching_action() {
    let mut e = entrada_demo();
    e.goal = "water".into();
    let res = orientar(&e).unwrap();
    let riparian = res.actions.iter().find(|a| a.code == "riparian").unwrap();
    let base = orientar(&entrada_demo()).unwrap();
    let base_riparian = base.actions.iter().find(|a| a.code == "riparian").unwrap();
    assert!(riparian.priority > base_riparian.priority);
}

#[test]
fn json_roundtrip_and_validation() {
    let e = Entrada::from_json(
        r#"{"areaHa": 3.5, "nativeCoverPct": 60, "waterDistanceM": 40,
            "connectivityPct": 80, "pollinatorPct": 70, "goal": "pollination"}"#,
    )
    .unwrap();
    assert_eq!(e.goal, "pollination");
    assert!(Entrada::from_json(r#"{"areaHa": -1}"#).is_err());
    let mut bad = entrada_demo();
    bad.native_cover_pct = 140.0;
    assert!(orientar(&bad).is_err());
}

#[test]
fn chart_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("native_planting") || grafico_svg().contains("corridor"));
}

#[test]
fn trilingual_page_and_readmes() {
    for s in [
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage",
        "Biodiversity Guide", "Guia de Biodiversidade", "Guía de Biodiversidad",
    ] {
        assert!(PAGINA_HTML.contains(s), "page missing {s}");
    }
    // Every i18n key appears once per language (en/pt/es dictionaries).
    for key in ["\"act_corridor\"", "\"act_riparian\"", "\"step_monitoring\"", "\"step_corridor\""] {
        assert_eq!(PAGINA_HTML.matches(key).count(), 3, "key {key} not in 3 languages");
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {f}"));
        for link in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(link), "{f} missing link {link}");
        }
    }
}
