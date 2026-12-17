use ara1279::grafico::demo_chart_svg;
use ara1279::json::parse_scenario;
use ara1279::nucleo::{demo_scenario, simulate, summary_json, verdict, Scenario};
use ara1279::web::PAGE;

#[test]
fn demo_base_numbers() {
    let sim = simulate(&demo_scenario()).unwrap();
    let b = sim.base();
    assert_eq!(b.facilitator_cost, 2880.0);
    assert_eq!(b.materials_cost, 1080.0);
    assert_eq!(b.platform_cost, 1200.0);
    assert_eq!(b.participant_time_cost, 14592.0);
    assert_eq!(b.total_cost, 19752.0);
    assert_eq!(b.cost_per_person, 823.0);
    assert_eq!(b.monthly_benefit, 4377.6);
    assert_eq!(b.total_benefit, 39398.4);
    assert_eq!(b.net_benefit, 19646.4);
    assert_eq!(b.roi_pct, 99.47);
    assert_eq!(b.payback_months, Some(4.51));
}

#[test]
fn scenario_ordering() {
    let sim = simulate(&demo_scenario()).unwrap();
    assert_eq!(sim.variants.len(), 3);
    assert_eq!(sim.variants[0].kind, "conservative");
    assert_eq!(sim.variants[1].kind, "base");
    assert_eq!(sim.variants[2].kind, "optimistic");
    assert!(sim.variants[0].roi_pct < sim.variants[1].roi_pct);
    assert!(sim.variants[1].roi_pct < sim.variants[2].roi_pct);
    assert!(sim.variants[0].total_cost > sim.variants[1].total_cost);
    assert!(sim.variants[2].total_benefit > sim.variants[1].total_benefit);
    // Participant time is identical across variants.
    assert_eq!(
        sim.variants[0].participant_time_cost,
        sim.variants[2].participant_time_cost
    );
}

#[test]
fn verdict_thresholds() {
    assert_eq!(verdict(150.0), "strong");
    assert_eq!(verdict(100.0), "strong");
    assert_eq!(verdict(0.0), "positive");
    assert_eq!(verdict(-10.0), "marginal");
    assert_eq!(verdict(-80.0), "negative");
}

#[test]
fn zero_gain_never_pays_back() {
    let mut s = demo_scenario();
    s.productivity_gain_pct = 0.0;
    let sim = simulate(&s).unwrap();
    assert_eq!(sim.base().total_benefit, 0.0);
    assert_eq!(sim.base().payback_months, None);
    assert_eq!(sim.base().roi_pct, -100.0);
    assert_eq!(sim.base().verdict, "negative");
    assert!(summary_json(&sim).contains("\"payback_months\":null"));
}

#[test]
fn validation_errors() {
    let mut s = demo_scenario();
    s.participants = 0.0;
    assert!(simulate(&s).is_err());
    let mut s = demo_scenario();
    s.hours = 0.0;
    assert!(simulate(&s).is_err());
    let mut s = demo_scenario();
    s.productivity_gain_pct = 101.0;
    assert!(simulate(&s).is_err());
    let mut s = demo_scenario();
    s.facilitator_rate = -1.0;
    assert!(simulate(&s).is_err());
    let mut s = demo_scenario();
    s.effect_months = 121.0;
    assert!(simulate(&s).is_err());
    let mut s = demo_scenario();
    s.name = "  ".into();
    assert!(simulate(&s).is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/treinamento.json").unwrap();
    let s = parse_scenario(&raw).unwrap();
    assert_eq!(s, demo_scenario());
    let sim = simulate(&s).unwrap();
    let json = summary_json(&sim);
    assert!(json.contains("\"agent\":\"ara1279\""));
    assert!(json.contains("\"total_cost\":19752"));
    assert!(json.contains("\"kind\":\"conservative\""));
    assert!(json.contains("\"kind\":\"optimistic\""));
}

#[test]
fn parse_defaults_and_errors() {
    let s = parse_scenario(
        "{\"participants\":10,\"hours\":8,\"facilitator_rate\":100,\
         \"participant_hourly\":30,\"productivity_gain_pct\":2,\"effect_months\":6}",
    )
    .unwrap();
    assert_eq!(s.name, "Training program");
    assert_eq!(s.materials_per_person, 0.0);
    assert_eq!(s.platform_total, 0.0);
    assert_eq!(s.hours_per_month, 160.0);
    assert!(parse_scenario("{}").is_err());
    assert!(parse_scenario("not json").is_err());
}

#[test]
fn chart_deterministic() {
    assert_eq!(demo_chart_svg(), demo_chart_svg());
    let svg = demo_chart_svg();
    assert!(svg.contains("ARA 1279"));
    assert!(svg.contains("Conservative"));
    assert!(svg.contains("Optimistic"));
}

fn dict_keys(marker: &str, end_marker: &str) -> Vec<String> {
    let start = PAGE.find(marker).unwrap() + marker.len();
    let end = PAGE[start..].find(end_marker).unwrap() + start;
    let block = &PAGE[start..end];
    // A key is [a-z_]+ immediately before `:"` and preceded by `{` or `,`.
    let bytes = block.as_bytes();
    let mut keys = Vec::new();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b':' && bytes[i + 1] == b'"' {
            let mut j = i;
            while j > 0 && (bytes[j - 1].is_ascii_lowercase() || bytes[j - 1] == b'_') {
                j -= 1;
            }
            if j < i && (j == 0 || bytes[j - 1] == b'{' || bytes[j - 1] == b',') {
                keys.push(block[j..i].to_string());
            }
        }
        i += 1;
    }
    keys.sort();
    keys
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{",
        "pt:{",
        "es:{",
        "localStorage",
        "ara1279-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "type=\"range\"",
        "/api/simulate",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in the three dictionaries.
    let en = dict_keys("en:{", "},\npt:{");
    let pt = dict_keys("pt:{", "},\nes:{");
    let es = dict_keys("es:{", "}};");
    assert!(en.len() >= 40, "only {} keys", en.len());
    assert_eq!(en, pt);
    assert_eq!(pt, es);
    for key in ["title", "participants", "roi", "payback", "limits", "conservative"] {
        assert!(en.contains(&key.to_string()), "missing key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.md",
            "README.pt-BR.md",
            "README.es.md",
            "assets/demo.gif",
            "assets/print.png",
            "assets/grafico.svg",
            "assets/logo.svg",
            "12790",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}

#[test]
fn scaling_participants() {
    let one = Scenario {
        participants: 1.0,
        ..demo_scenario()
    };
    let many = Scenario {
        participants: 100.0,
        ..demo_scenario()
    };
    let a = simulate(&one).unwrap();
    let b = simulate(&many).unwrap();
    // Fixed facilitator/platform costs spread out: cost per person drops.
    assert!(b.base().cost_per_person < a.base().cost_per_person);
    assert!(b.base().total_benefit > a.base().total_benefit);
}
