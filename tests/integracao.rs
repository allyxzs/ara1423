use ara1423::grafico::chart_svg;
use ara1423::json::get_number;
use ara1423::nucleo::{analyze, demo_json, Input, DEMO};
use ara1423::web::PAGE;

fn close(a: f64, b: f64, tol: f64) { assert!((a - b).abs() < tol, "{} vs {}", a, b); }

#[test]
fn leo_to_geo_hohmann() {
    let r = analyze(&DEMO).unwrap();
    close(r.hohmann_dv1, 2.398, 0.01);
    close(r.hohmann_dv2, 1.457, 0.01);
    close(r.hohmann_total, 3.854, 0.01);
    close(r.hohmann_time_h, 5.29, 0.05);
}
#[test]
fn circular_speeds() {
    let r = analyze(&DEMO).unwrap();
    close(r.v1, 7.669, 0.01);
    close(r.v2, 3.075, 0.01);
}
#[test]
fn bielliptic_loses_for_geo_but_wins_far_out() {
    let r = analyze(&DEMO).unwrap();
    assert!(!r.bielliptic_wins);
    assert!(r.saving < 0.0);
    // Very large radius ratio: bi-elliptic eventually wins.
    let far = analyze(&Input { mu: 398600.4418, r1: 6778.0, r2: 200000.0, rb: 900000.0 }).unwrap();
    assert!(far.bielliptic_wins, "saving {}", far.saving);
    assert!(far.bielliptic_time_h > far.hohmann_time_h);
}
#[test]
fn inward_transfer() {
    let r = analyze(&Input { r1: 42164.0, r2: 6778.0, ..DEMO }).unwrap();
    close(r.hohmann_total, 3.854, 0.01);
}
#[test]
fn validation() {
    assert!(analyze(&Input { rb: 10000.0, ..DEMO }).is_err());
    assert!(analyze(&Input { mu: 0.0, ..DEMO }).is_err());
    assert!(analyze(&Input { r1: -5.0, ..DEMO }).is_err());
}
#[test]
fn json_extraction() {
    assert_eq!(get_number("{\"r1_km\": 6778, \"x\": 1}", "r1_km"), Some(6778.0));
    assert_eq!(get_number("{}", "r1_km"), None);
}
#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("#a3e635"));
}
#[test]
fn demo_json_shape() {
    let d = demo_json();
    assert!(d.contains("\"verdict\":\"hohmann\""));
    assert!(d.contains("hohmann_total_km_s"));
}
#[test]
fn i18n_dictionaries_same_key_count() {
    // Count "key":" occurrences inside each language object of the embedded I18N.
    let start = PAGE.find("var I18N=").unwrap();
    let seg = &PAGE[start..];
    let counts: Vec<usize> = ["\"en\":{", "\"pt\":{", "\"es\":{"]
        .iter()
        .map(|marker| {
            let s = seg.find(marker).unwrap() + marker.len();
            let tail = &seg[s..];
            let end = tail.find("},\"").unwrap_or(tail.find("};").unwrap());
            tail[..end].matches("\":\"").count()
        })
        .collect();
    assert_eq!(counts[0], counts[1], "en vs pt keys");
    assert_eq!(counts[0], counts[2], "en vs es keys");
    assert!(counts[0] > 20);
}
#[test]
fn selector_storage_and_readmes() {
    for token in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1423-lang"] {
        assert!(PAGE.contains(token), "missing {}", token);
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", root, name)).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{} missing {}", name, link);
        }
    }
}
