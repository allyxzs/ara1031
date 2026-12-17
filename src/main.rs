//! ARA 1031 Biodiversity Guide — CLI + local server (127.0.0.1:10310).
use std::io::{Read, Write};
use std::net::TcpListener;

use ara1031::grafico::grafico_svg;
use ara1031::nucleo::{entrada_demo, orientar, Entrada, Resultado};
use ara1031::pagina::PAGINA_HTML;
use ara1031::{PORTA_PADRAO, VERSAO};

fn resumo(lang: &str) -> &'static str {
    match lang {
        "pt" => "Demo do Guia de Biodiversidade (local fictício, referência fixa): primeira parada da trilha",
        "es" => "Demo de la Guía de Biodiversidad (sitio ficticio, referencia fija): primera parada del sendero",
        _ => "Biodiversity Guide demo (fictional site, fixed reference): first trail stop",
    }
}

fn imprimir(res: &Resultado, lang: &str) {
    println!("{} {}", resumo(lang), res.actions[0].code);
    println!("{}", res.to_json());
}

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
}

fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA_PADRAO))?;
    println!("ARA 1031 Biodiversity Guide at http://127.0.0.1:{PORTA_PADRAO}");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut buf = vec![0u8; 65536];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or("");
            let path = parts.next().unwrap_or("/");
            match (method, path) {
                ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", PAGINA_HTML),
                ("GET", "/api/health") => responder(
                    &mut stream, "200 OK", "application/json",
                    &format!("{{\"ok\":true,\"agente\":\"ara1031\",\"porta\":{PORTA_PADRAO}}}"),
                ),
                ("GET", "/api/demo") => {
                    let res = orientar(&entrada_demo()).expect("demo válida");
                    responder(&mut stream, "200 OK", "application/json", &res.to_json());
                }
                ("POST", "/api/orientar") => {
                    let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                    match Entrada::from_json(body).and_then(|e| orientar(&e)) {
                        Ok(res) => responder(&mut stream, "200 OK", "application/json", &res.to_json()),
                        Err(err) => responder(
                            &mut stream, "400 Bad Request", "application/json",
                            &format!("{{\"error\":\"{}\"}}", err.replace('"', "'")),
                        ),
                    }
                }
                _ => responder(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
            }
        });
    }
    Ok(())
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < argv.len() {
        if argv[i] == "--lang" && i + 1 < argv.len() {
            lang = argv[i + 1].clone();
            i += 2;
        } else {
            args.push(argv[i].clone());
            i += 1;
        }
    }
    let uso = "usage: ara1031 demo|orientar <file.json>|grafico [path]|serve [--version] [--lang en|pt|es]";
    let code = match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => {
            println!("ara1031 {VERSAO}");
            0
        }
        Some("demo") => match orientar(&entrada_demo()) {
            Ok(res) => { imprimir(&res, &lang); 0 }
            Err(e) => { eprintln!("{e}"); 1 }
        },
        Some("orientar") => match args.get(1) {
            Some(path) => {
                let r = std::fs::read_to_string(path)
                    .map_err(|e| e.to_string())
                    .and_then(|t| Entrada::from_json(&t))
                    .and_then(|e| orientar(&e));
                match r {
                    Ok(res) => { imprimir(&res, &lang); 0 }
                    Err(e) => { eprintln!("{e}"); 1 }
                }
            }
            None => { eprintln!("{uso}"); 2 }
        },
        Some("grafico") => {
            let out = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            match std::fs::write(&out, grafico_svg()) {
                Ok(()) => { println!("grafico: {out}"); 0 }
                Err(e) => { eprintln!("{e}"); 1 }
            }
        }
        Some("serve") => match serve() {
            Ok(()) => 0,
            Err(e) => { eprintln!("{e}"); 1 }
        },
        _ => { eprintln!("{uso}"); 2 }
    };
    std::process::exit(code);
}
