//! CLI: demo | transfer <file.json> | grafico [path] | serve | --version [--lang en|pt|es]
use ara1423::grafico::chart_svg;
use ara1423::json::get_number;
use ara1423::nucleo::{analyze, Input, DEMO};
use ara1423::web::serve;

fn print_result(inp: &Input) -> Result<(), String> {
    let r = analyze(inp)?;
    println!("hohmann_dv1_km_s: {:.4}", r.hohmann_dv1);
    println!("hohmann_dv2_km_s: {:.4}", r.hohmann_dv2);
    println!("hohmann_total_km_s: {:.4}", r.hohmann_total);
    println!("hohmann_time_h: {:.3}", r.hohmann_time_h);
    println!("bielliptic_total_km_s: {:.4}", r.bielliptic_total);
    println!("bielliptic_time_h: {:.3}", r.bielliptic_time_h);
    println!("v1_km_s: {:.4}", r.v1);
    println!("v2_km_s: {:.4}", r.v2);
    println!("saving_km_s: {:.4}", r.saving);
    println!("verdict: {}", if r.bielliptic_wins { "bielliptic" } else { "hohmann" });
    Ok(())
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    if let Some(i) = args.iter().position(|x| x == "--lang") {
        if i + 1 < args.len() { lang = args[i + 1].clone(); args.drain(i..=i + 1); }
    }
    let head = match lang.as_str() {
        "pt" => "Calculadora de Transferência Orbital — LEO para GEO",
        "es" => "Calculadora de Transferencia Orbital — LEO a GEO",
        _ => "Orbit Transfer Calculator — LEO to GEO",
    };
    let code = run(&args, head);
    std::process::exit(code);
}

fn run(args: &[String], head: &str) -> i32 {
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        println!("usage: ara1423 demo|transfer <file.json>|grafico [path]|serve|--version [--lang en|pt|es]");
        return 0;
    }
    match args[0].as_str() {
        "--version" => { println!("ara1423 1.0.0"); 0 }
        "demo" => { println!("{}", head); match print_result(&DEMO) { Ok(()) => 0, Err(e) => { eprintln!("error: {}", e); 1 } } }
        "transfer" => {
            let body = match args.get(1).and_then(|p| std::fs::read_to_string(p).ok()) {
                Some(b) => b,
                None => { eprintln!("error: cannot read example file"); return 1; }
            };
            let inp = Input {
                mu: get_number(&body, "mu_km3_s2").unwrap_or(0.0),
                r1: get_number(&body, "r1_km").unwrap_or(0.0),
                r2: get_number(&body, "r2_km").unwrap_or(0.0),
                rb: get_number(&body, "rb_km").unwrap_or(0.0),
            };
            match print_result(&inp) { Ok(()) => 0, Err(e) => { eprintln!("error: {}", e); 1 } }
        }
        "grafico" => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(path, chart_svg()) {
                Ok(()) => { println!("{}", path); 0 }
                Err(e) => { eprintln!("error: {}", e); 1 }
            }
        }
        "serve" => match serve() { Ok(()) => 0, Err(e) => { eprintln!("error: {}", e); 1 } },
        _ => { eprintln!("unknown command"); 2 }
    }
}
