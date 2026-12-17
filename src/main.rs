use ara1279::grafico::demo_chart_svg;
use ara1279::json::parse_scenario;
use ara1279::nucleo::{demo_scenario, simulate, summary_json, Simulation};
use ara1279::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(sim: &Simulation, lang: &str) {
    let (title, labels, kinds): (&str, [&str; 8], [&str; 3]) = match lang {
        "pt" => (
            "ARA 1279 — Simulador de Treinamento Interno (demo, 2026-12-17)",
            [
                "custo total",
                "custo por pessoa",
                "benefício estimado",
                "benefício líquido",
                "payback (meses)",
                "nunca",
                "facilitador / materiais / plataforma / tempo",
                "participantes × horas",
            ],
            ["conservador", "base", "otimista"],
        ),
        "es" => (
            "ARA 1279 — Simulador de Capacitación Interna (demo, 2026-12-17)",
            [
                "costo total",
                "costo por persona",
                "beneficio estimado",
                "beneficio neto",
                "payback (meses)",
                "nunca",
                "facilitador / materiales / plataforma / tiempo",
                "participantes × horas",
            ],
            ["conservador", "base", "optimista"],
        ),
        _ => (
            "ARA 1279 — Internal Training Simulator (demo, 2026-12-17)",
            [
                "total cost",
                "cost per person",
                "estimated benefit",
                "net benefit",
                "payback (months)",
                "never",
                "facilitator / materials / platform / time",
                "participants × hours",
            ],
            ["conservative", "base", "optimistic"],
        ),
    };
    let s = &sim.input;
    println!("{title}");
    println!(
        "{} — {} {:.0} × {:.0}h · gain {:.1}% · effect {:.0} mo",
        s.name, labels[7], s.participants, s.hours, s.productivity_gain_pct, s.effect_months
    );
    for (i, v) in sim.variants.iter().enumerate() {
        let payback = match v.payback_months {
            Some(p) => format!("{p:.2}"),
            None => labels[5].to_string(),
        };
        println!(
            "- {:<13} {} {:>10.2} · {} {:>9.2} · {} {:>10.2} · {} {:>10.2} · ROI {:>7.1}% · {} {} · {}",
            kinds[i],
            labels[0],
            v.total_cost,
            labels[1],
            v.cost_per_person,
            labels[2],
            v.total_benefit,
            labels[3],
            v.net_benefit,
            v.roi_pct,
            labels[4],
            payback,
            v.verdict
        );
    }
    let b = sim.base();
    println!(
        "{}: {:.2} / {:.2} / {:.2} / {:.2}",
        labels[6], b.facilitator_cost, b.materials_cost, b.platform_cost, b.participant_time_cost
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12790").expect("bind 127.0.0.1:12790");
    println!("ARA 1279 Internal Training Simulator at http://127.0.0.1:12790");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1279\",\"porta\":12790}",
            );
        } else if first.starts_with("GET /api/demo") {
            let sim = simulate(&demo_scenario()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&sim));
        } else if first.starts_with("POST /api/simulate") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_scenario(body).and_then(|s| simulate(&s)) {
                Ok(sim) => respond(
                    &mut stream,
                    "200 OK",
                    "application/json",
                    &summary_json(&sim),
                ),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1279::json::escape(&e)),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1279 1.0.0"),
        "demo" => show(&simulate(&demo_scenario()).unwrap(), lang),
        "simulate" | "simular" => {
            let path = args
                .get(1)
                .expect("usage: ara1279 simulate exemplo/treinamento.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let scenario = parse_scenario(&raw).expect("parse scenario");
            show(&simulate(&scenario).expect("simulate"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, demo_chart_svg()).expect("write chart");
            println!("wrote {out}");
        }
        "serve" => serve(),
        _ => {
            eprintln!(
                "commands: demo | simulate <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]"
            );
            std::process::exit(2);
        }
    }
}
