//! Trilingual page (EN default, PT/ES) + local-only HTTP server.
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::json::get_number;
use crate::nucleo::{analyze, demo_json, input_json, result_json, Input};

pub const PORT: u16 = 14230;
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Orbit Transfer Calculator · ARA 1423</title>
<style>
:root{--acc:#a3e635;--acc2:#22d3ee;--bg:#070b12;--card:rgba(255,255,255,.055);--line:rgba(255,255,255,.13);--txt:#f2f6fb;--mut:#9fb2c3}
*{box-sizing:border-box}body{margin:0;font-family:ui-rounded,system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--acc) 26%,transparent),transparent 60%),radial-gradient(700px 480px at -10% 110%,color-mix(in srgb,var(--acc2) 18%,transparent),transparent 60%),var(--bg);color:var(--txt);min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}
.pill{background:var(--card);border:1px solid var(--line);border-radius:999px;padding:9px 16px;backdrop-filter:blur(10px);font-weight:700}
.pill b{color:var(--acc)}
.langs{display:flex;gap:6px;background:var(--card);border:1px solid var(--line);border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:var(--mut);font-weight:800;padding:7px 14px;border-radius:999px;cursor:pointer}
.langs button.on{background:var(--acc);color:#10131a}
h1{font-size:clamp(30px,5vw,52px);margin:26px 0 6px;letter-spacing:-.02em}
.sub{color:var(--mut);font-size:17px;max-width:720px;line-height:1.5}
.grid{display:grid;gap:18px;margin-top:26px}
.grid.tower{grid-template-columns:230px 1fr 1fr}.grid.board{grid-template-columns:1fr 1fr}.grid.stage{grid-template-columns:1fr 1.15fr}.grid.arc{grid-template-columns:1fr 1fr}
.heroWide{grid-column:1/-1;text-align:center}
.card{background:var(--card);border:1px solid var(--line);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35)}
.card h2{margin:0 0 16px;font-size:15px;text-transform:uppercase;letter-spacing:.14em;color:var(--acc)}
.heroSvg{width:100%;height:auto;max-height:340px}
.grid.tower .heroSvg{max-height:420px}
.heroLab{text-align:center;color:var(--mut);font-weight:700;margin-top:8px}
label{display:block;color:var(--mut);font-size:13px;font-weight:700;margin:0 0 6px}
.field{margin-bottom:14px}
input{width:100%;background:rgba(0,0,0,.35);border:1px solid var(--line);border-radius:14px;color:var(--txt);padding:12px 14px;font-size:16px;font-variant-numeric:tabular-nums}
input:focus{outline:2px solid var(--acc);border-color:transparent}
.btns{display:flex;flex-wrap:wrap;gap:10px;margin-top:18px}
button.act{border:0;border-radius:999px;padding:13px 24px;font-weight:800;font-size:15px;cursor:pointer;background:linear-gradient(120deg,var(--acc),var(--acc2));color:#10131a}
button.ghost{background:transparent;color:var(--txt);border:1px solid var(--line)}
.big{font-size:clamp(38px,6vw,62px);font-weight:900;letter-spacing:-.03em;line-height:1}
.big small{font-size:18px;color:var(--acc);font-weight:800}
.verdict{display:inline-block;margin:14px 0 4px;padding:8px 16px;border-radius:999px;background:color-mix(in srgb,var(--acc) 20%,transparent);border:1px solid var(--acc);font-weight:800}
.row{display:flex;justify-content:space-between;gap:16px;flex-wrap:wrap;padding:11px 2px;border-bottom:1px dashed var(--line)}
.row span{color:var(--mut)} .row b{font-variant-numeric:tabular-nums;text-align:right}
.note{margin-top:18px;color:var(--mut);line-height:1.55;background:rgba(0,0,0,.25);border:1px solid var(--line);border-radius:18px;padding:16px 18px}
.err{color:#fda4af;font-weight:700;min-height:20px;margin-top:10px}
footer{margin-top:26px;color:var(--mut);font-size:13px;text-align:center}
@media(max-width:820px){.grid.tower,.grid.board,.grid.stage,.grid.arc{grid-template-columns:1fr}}
</style></head><body><div class="wrap">
<header><div class="brand"><span class="pill">ARA <b>1423</b></span><span class="pill">127.0.0.1:14230</span></div>
<nav class="langs" aria-label="Language"><button data-lang="en" class="on">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<main class="grid board">
<section class="card heroWide"><svg viewBox="0 0 520 300" class="heroSvg" aria-hidden="true"><circle cx="260" cy="150" r="34" fill="#a3e635" opacity=".85"/><circle cx="260" cy="150" r="72" fill="none" stroke="rgba(255,255,255,.35)" stroke-dasharray="4 6"/><circle cx="260" cy="150" r="132" fill="none" stroke="rgba(255,255,255,.35)" stroke-dasharray="4 6"/><ellipse cx="260" cy="150" rx="132" ry="102" fill="none" stroke="#a3e635" stroke-width="3" transform="rotate(-18 260 150)"/><circle cx="392" cy="108" r="7" fill="#22d3ee"/><circle cx="196" cy="196" r="7" fill="#a3e635"/><path d="M392 108l26-20M196 196l-26 18" stroke="#22d3ee" stroke-width="3"/></svg><p class="heroLab" data-i18n="hero"></p></section>
<section class="card"><h2 data-i18n="inputs"></h2><div id="fields"></div>
<div class="btns"><button class="act" id="calc" data-i18n="calculate"></button><button class="act ghost" id="demo" data-i18n="demoBtn"></button></div>
<p class="err" id="err"></p></section>
<section class="card"><h2 data-i18n="results"></h2><div class="big" id="big">—</div>
<div><span class="verdict" id="verdict" hidden></span></div><div id="rows"></div>
<p class="note" data-i18n="note"></p></section>
</main><footer data-i18n="footer"></footer></div>
<script>
var I18N={"en":{"inputs":"Inputs","calculate":"Calculate","demoBtn":"Load demo","results":"Results","error":"Check the inputs: values must be positive and consistent.","footer":"Local-first · runs only on 127.0.0.1 · no telemetry · English / Português / Español","title":"Orbit Transfer Calculator","subtitle":"Hohmann vs bi-elliptic transfers, priced in delta-v and hours.","hero":"Transfer ellipse board","note":"Circular, coplanar, impulsive burns only. No plane change, no finite-burn or perturbation losses.","f_mu_km3_s2":"Gravitational parameter μ (km³/s²)","f_r1_km":"Initial orbit radius r1 (km)","f_r2_km":"Final orbit radius r2 (km)","f_rb_km":"Bi-elliptic apoapsis rb (km)","r_hohmann_dv1_km_s":"Hohmann burn 1","r_hohmann_dv2_km_s":"Hohmann burn 2","r_hohmann_total_km_s":"Hohmann total Δv","r_hohmann_time_h":"Hohmann transfer time","r_bielliptic_total_km_s":"Bi-elliptic total Δv","r_bielliptic_time_h":"Bi-elliptic transfer time","r_v1_km_s":"Circular speed at r1","r_v2_km_s":"Circular speed at r2","r_saving_km_s":"Bi-elliptic saving (if +)","v_hohmann":"Hohmann is cheaper here","v_bielliptic":"Bi-elliptic wins on Δv (but is slower)"},"pt":{"inputs":"Entradas","calculate":"Calcular","demoBtn":"Carregar demo","results":"Resultados","error":"Confira as entradas: valores devem ser positivos e consistentes.","footer":"Local e privado · roda só em 127.0.0.1 · sem telemetria · English / Português / Español","title":"Orbit Transfer Calculator","subtitle":"Transferências de Hohmann vs bielíptica, precificadas em delta-v e horas.","hero":"Quadro da elipse de transferência","note":"Órbitas circulares, coplanares, queimas impulsivas. Sem mudança de plano nem perdas reais.","f_mu_km3_s2":"Parâmetro gravitacional μ (km³/s²)","f_r1_km":"Raio da órbita inicial r1 (km)","f_r2_km":"Raio da órbita final r2 (km)","f_rb_km":"Apoastro bielíptico rb (km)","r_hohmann_dv1_km_s":"Queima 1 de Hohmann","r_hohmann_dv2_km_s":"Queima 2 de Hohmann","r_hohmann_total_km_s":"Δv total de Hohmann","r_hohmann_time_h":"Tempo de transferência Hohmann","r_bielliptic_total_km_s":"Δv total bielíptico","r_bielliptic_time_h":"Tempo bielíptico","r_v1_km_s":"Velocidade circular em r1","r_v2_km_s":"Velocidade circular em r2","r_saving_km_s":"Economia bielíptica (se +)","v_hohmann":"Hohmann sai mais barato aqui","v_bielliptic":"Bielíptica vence no Δv (mas é lenta)"},"es":{"inputs":"Entradas","calculate":"Calcular","demoBtn":"Cargar demo","results":"Resultados","error":"Revisa las entradas: los valores deben ser positivos y consistentes.","footer":"Local y privado · solo en 127.0.0.1 · sin telemetría · English / Português / Español","title":"Orbit Transfer Calculator","subtitle":"Transferencias de Hohmann vs bielíptica, con precio en delta-v y horas.","hero":"Tablero de la elipse de transferencia","note":"Órbitas circulares, coplanares, encendidos impulsivos. Sin cambio de plano ni pérdidas reales.","f_mu_km3_s2":"Parámetro gravitacional μ (km³/s²)","f_r1_km":"Radio de la órbita inicial r1 (km)","f_r2_km":"Radio de la órbita final r2 (km)","f_rb_km":"Apoastro bielíptico rb (km)","r_hohmann_dv1_km_s":"Encendido 1 de Hohmann","r_hohmann_dv2_km_s":"Encendido 2 de Hohmann","r_hohmann_total_km_s":"Δv total de Hohmann","r_hohmann_time_h":"Tiempo de transferencia Hohmann","r_bielliptic_total_km_s":"Δv total bielíptico","r_bielliptic_time_h":"Tiempo bielíptico","r_v1_km_s":"Velocidad circular en r1","r_v2_km_s":"Velocidad circular en r2","r_saving_km_s":"Ahorro bielíptico (si +)","v_hohmann":"Hohmann es más barato aquí","v_bielliptic":"La bielíptica gana en Δv (pero es lenta)"}};
var FIELDS=[{"id": "mu_km3_s2", "def": 398600.4418}, {"id": "r1_km", "def": 6778}, {"id": "r2_km", "def": 42164}, {"id": "rb_km", "def": 120000}], RESULTS=[{"id": "hohmann_dv1_km_s", "unit": "km/s"}, {"id": "hohmann_dv2_km_s", "unit": "km/s"}, {"id": "hohmann_total_km_s", "unit": "km/s"}, {"id": "hohmann_time_h", "unit": "h"}, {"id": "bielliptic_total_km_s", "unit": "km/s"}, {"id": "bielliptic_time_h", "unit": "h"}, {"id": "v1_km_s", "unit": "km/s"}, {"id": "v2_km_s", "unit": "km/s"}, {"id": "saving_km_s", "unit": "km/s"}], ENDPOINT="/api/transfer";
var lang=localStorage.getItem("ara1423-lang")||"en"; if(!I18N[lang]) lang="en";
var last=null;
function t(k){return I18N[lang][k]||k;}
function fmt(v){ if(typeof v!=="number") return String(v); var a=Math.abs(v);
  if(a>=10000) return v.toLocaleString("en-US",{maximumFractionDigits:0});
  if(a>=100) return v.toFixed(1); if(a>=1) return v.toFixed(3).replace(/0+$/,"").replace(/\.$/,"");
  return v.toFixed(4).replace(/0+$/,"").replace(/\.$/,""); }
function buildFields(){ var box=document.getElementById("fields"); box.innerHTML="";
  FIELDS.forEach(function(f){ var d=document.createElement("div"); d.className="field";
    var l=document.createElement("label"); l.textContent=t("f_"+f.id); l.htmlFor="in_"+f.id;
    var i=document.createElement("input"); i.id="in_"+f.id; i.type="number"; i.step="any"; i.value=f.def;
    d.appendChild(l); d.appendChild(i); box.appendChild(d); }); }
function render(){ if(!last) return; var r=last.result||last;
  var first=RESULTS[0]; document.getElementById("big").innerHTML=fmt(r[first.id])+" <small>"+first.unit+"</small>";
  var vd=document.getElementById("verdict");
  if(r.verdict){ vd.hidden=false; vd.textContent=t("v_"+r.verdict); } else vd.hidden=true;
  var rows=document.getElementById("rows"); rows.innerHTML="";
  RESULTS.forEach(function(x){ var d=document.createElement("div"); d.className="row";
    var s=document.createElement("span"); s.textContent=t("r_"+x.id);
    var b=document.createElement("b"); b.textContent=fmt(r[x.id])+(x.unit?" "+x.unit:"");
    d.appendChild(s); d.appendChild(b); rows.appendChild(d); }); }
function applyLang(){ document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  document.querySelectorAll("[data-i18n]").forEach(function(el){ el.textContent=t(el.getAttribute("data-i18n")); });
  document.querySelectorAll(".langs button").forEach(function(b){ b.classList.toggle("on",b.getAttribute("data-lang")===lang); });
  var keep={}; FIELDS.forEach(function(f){ var i=document.getElementById("in_"+f.id); if(i) keep[f.id]=i.value; });
  buildFields(); FIELDS.forEach(function(f){ if(keep[f.id]!==undefined) document.getElementById("in_"+f.id).value=keep[f.id]; });
  render(); }
document.querySelectorAll(".langs button").forEach(function(b){ b.addEventListener("click",function(){
  lang=b.getAttribute("data-lang"); localStorage.setItem("ara1423-lang",lang); applyLang(); }); });
function collect(){ var o={}; FIELDS.forEach(function(f){ o[f.id]=parseFloat(document.getElementById("in_"+f.id).value); }); return o; }
document.getElementById("calc").addEventListener("click",function(){
  fetch(ENDPOINT,{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(collect())})
   .then(function(r){ if(!r.ok) throw new Error("bad"); return r.json(); })
   .then(function(j){ last=j; document.getElementById("err").textContent=""; render(); })
   .catch(function(){ document.getElementById("err").textContent=t("error"); }); });
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(function(j){ last=j;
    if(j.input) FIELDS.forEach(function(f){ if(j.input[f.id]!==undefined) document.getElementById("in_"+f.id).value=j.input[f.id]; });
    document.getElementById("err").textContent=""; render(); }); });
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(function(j){ last=j; render(); }).catch(function(){});
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u32, ctype: &str, body: &str) {
    let status = if code == 200 { "OK" } else if code == 400 { "Bad Request" } else { "Not Found" };
    let msg = format!("HTTP/1.1 {} {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                      code, status, ctype, body.len(), body);
    let _ = stream.write_all(msg.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1423 Orbit Transfer Calculator at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 16384];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.split_whitespace();
        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("/");
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        match (method, path) {
            ("GET", "/") | ("GET", "/index.html") => respond(&mut stream, 200, "text/html", PAGE),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                "{\"ok\":true,\"agente\":\"ara1423\",\"porta\":14230}"),
            ("GET", "/api/demo") => respond(&mut stream, 200, "application/json", &demo_json()),
            ("POST", "/api/transfer") => {
                let inp = Input {
                    mu: get_number(body, "mu_km3_s2").unwrap_or(0.0),
                    r1: get_number(body, "r1_km").unwrap_or(0.0),
                    r2: get_number(body, "r2_km").unwrap_or(0.0),
                    rb: get_number(body, "rb_km").unwrap_or(0.0),
                };
                match analyze(&inp) {
                    Ok(r) => respond(&mut stream, 200, "application/json",
                        &format!("{{\"input\":{},\"result\":{}}}", input_json(&inp), result_json(&r))),
                    Err(e) => respond(&mut stream, 400, "application/json",
                        &format!("{{\"error\":\"{}\"}}", e)),
                }
            }
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
