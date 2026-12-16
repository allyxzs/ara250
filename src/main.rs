//! CLI do ARA 250: demo, analisar, grafico, serve, --version.
use ara250::grafico::grafico_svg;
use ara250::nucleo::{analisar, demo, formatar, parse_cartoes, PORTA, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 250 · Quadros Colaborativos — ideias visuais construídas em grupo

Uso:
  ara250 demo                        quadro fictício analisado (offline)
  ara250 analisar <arquivo.jsonl>    analisa o seu quadro (1 cartão por linha)
  ara250 grafico [caminho.svg]       gera o gráfico (padrão: assets/grafico.svg)
  ara250 serve [--porta N]           página local em 127.0.0.1:2500
  ara250 --version
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("");
    let resultado: Result<(), String> = (|| {
        match comando {
            "" | "-h" | "--help" | "ajuda" => print!("{AJUDA}"),
            "--version" => println!("ara250 {VERSAO}"),
            "demo" => println!("{}", formatar(&demo())),
            "analisar" => {
                let caminho = args
                    .get(1)
                    .ok_or("uso: ara250 analisar <arquivo.jsonl>")?;
                let conteudo = std::fs::read_to_string(caminho)
                    .map_err(|e| format!("não li {caminho}: {e}"))?;
                println!("{}", formatar(&analisar(parse_cartoes(&conteudo)?)));
            }
            "grafico" => {
                let destino = args
                    .get(1)
                    .cloned()
                    .unwrap_or_else(|| "assets/grafico.svg".to_string());
                if let Some(pasta) = std::path::Path::new(&destino).parent() {
                    if !pasta.as_os_str().is_empty() {
                        std::fs::create_dir_all(pasta)
                            .map_err(|e| format!("não criei a pasta: {e}"))?;
                    }
                }
                std::fs::write(&destino, grafico_svg(None))
                    .map_err(|e| format!("não escrevi {destino}: {e}"))?;
                println!("gráfico gerado em {destino}");
            }
            "serve" => {
                let mut porta = PORTA;
                if let Some(pos) = args.iter().position(|a| a == "--porta") {
                    porta = args
                        .get(pos + 1)
                        .and_then(|v| v.parse().ok())
                        .ok_or("uso: ara250 serve [--porta N]")?;
                }
                ara250::web::serve(porta)?;
            }
            outro => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
        }
        Ok(())
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
