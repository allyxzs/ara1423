//! Hohmann and bi-elliptic transfer math (circular, coplanar, impulsive).

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub mu: f64,
    pub r1: f64,
    pub r2: f64,
    pub rb: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Result_ {
    pub hohmann_dv1: f64,
    pub hohmann_dv2: f64,
    pub hohmann_total: f64,
    pub hohmann_time_h: f64,
    pub bielliptic_total: f64,
    pub bielliptic_time_h: f64,
    pub v1: f64,
    pub v2: f64,
    pub saving: f64,
    pub bielliptic_wins: bool,
}

pub const DEMO: Input = Input { mu: 398600.4418, r1: 6778.0, r2: 42164.0, rb: 120000.0 };

fn vis_viva(mu: f64, r: f64, a: f64) -> f64 {
    (mu * (2.0 / r - 1.0 / a)).sqrt()
}

pub fn analyze(inp: &Input) -> std::result::Result<Result_, String> {
    for (name, v) in [("mu_km3_s2", inp.mu), ("r1_km", inp.r1), ("r2_km", inp.r2), ("rb_km", inp.rb)] {
        if !v.is_finite() || v <= 0.0 {
            return Err(format!("{} must be a positive number", name));
        }
    }
    if inp.rb <= inp.r1.max(inp.r2) {
        return Err("rb_km must exceed both orbit radii".to_string());
    }
    let v1 = (inp.mu / inp.r1).sqrt();
    let v2 = (inp.mu / inp.r2).sqrt();
    let a = (inp.r1 + inp.r2) / 2.0;
    let dv1 = (vis_viva(inp.mu, inp.r1, a) - v1).abs();
    let dv2 = (v2 - vis_viva(inp.mu, inp.r2, a)).abs();
    let hohmann_total = dv1 + dv2;
    let hohmann_time_h = std::f64::consts::PI * (a.powi(3) / inp.mu).sqrt() / 3600.0;
    let a1 = (inp.r1 + inp.rb) / 2.0;
    let a2 = (inp.r2 + inp.rb) / 2.0;
    let bi = (vis_viva(inp.mu, inp.r1, a1) - v1).abs()
        + (vis_viva(inp.mu, inp.rb, a2) - vis_viva(inp.mu, inp.rb, a1)).abs()
        + (v2 - vis_viva(inp.mu, inp.r2, a2)).abs();
    let bi_time = (std::f64::consts::PI * (a1.powi(3) / inp.mu).sqrt()
        + std::f64::consts::PI * (a2.powi(3) / inp.mu).sqrt()) / 3600.0;
    Ok(Result_ {
        hohmann_dv1: dv1,
        hohmann_dv2: dv2,
        hohmann_total,
        hohmann_time_h,
        bielliptic_total: bi,
        bielliptic_time_h: bi_time,
        v1,
        v2,
        saving: hohmann_total - bi,
        bielliptic_wins: bi < hohmann_total,
    })
}

pub fn input_json(inp: &Input) -> String {
    format!("{{\"mu_km3_s2\":{},\"r1_km\":{},\"r2_km\":{},\"rb_km\":{}}}",
            inp.mu, inp.r1, inp.r2, inp.rb)
}

pub fn result_json(r: &Result_) -> String {
    format!(
        "{{\"hohmann_dv1_km_s\":{:.4},\"hohmann_dv2_km_s\":{:.4},\"hohmann_total_km_s\":{:.4},\"hohmann_time_h\":{:.3},\"bielliptic_total_km_s\":{:.4},\"bielliptic_time_h\":{:.3},\"v1_km_s\":{:.4},\"v2_km_s\":{:.4},\"saving_km_s\":{:.4},\"verdict\":\"{}\"}}",
        r.hohmann_dv1, r.hohmann_dv2, r.hohmann_total, r.hohmann_time_h,
        r.bielliptic_total, r.bielliptic_time_h, r.v1, r.v2, r.saving,
        if r.bielliptic_wins { "bielliptic" } else { "hohmann" }
    )
}

pub fn demo_json() -> String {
    let r = analyze(&DEMO).expect("demo is valid");
    format!("{{\"input\":{},\"result\":{},\"reference_date\":\"2026-12-18\"}}",
            input_json(&DEMO), result_json(&r))
}
