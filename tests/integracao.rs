use ara250::grafico::grafico_svg;
use ara250::nucleo::{analisar, analise_json, demo, formatar, mascarar, parse_cartoes};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn demo_deterministica_e_valores() {
    let a = demo();
    assert_eq!(a, demo());
    assert_eq!(a.total, 12);
    assert_eq!(a.sem_tema, 2);
    assert_eq!(a.indice_consenso, 49);
    assert_eq!(a.temas[0].nome, "verde");
    assert_eq!((a.temas[0].cartoes, a.temas[0].votos), (4, 38));
    assert_eq!(a.ranking[0].id, "c1");
    assert_eq!(a.ranking[0].votos, 14);
    assert_eq!(a.colunas[0], ("ideias".to_string(), 6));
    assert_eq!(a.colunas[2], ("decidido".to_string(), 3));
}

#[test]
fn duplicados_e_sugestao_de_tema() {
    let a = demo();
    assert_eq!(a.duplicados.len(), 1);
    assert_eq!(a.duplicados[0].1, vec!["c1".to_string(), "c8".to_string()]);
    assert_eq!(a.sugestoes, vec![("c10".to_string(), "verde".to_string())]);
}

#[test]
fn segredo_mascarado_em_toda_saida() {
    let a = demo();
    let tudo = format!("{}{}", formatar(&a), analise_json(&a));
    assert!(!tudo.contains("exemplo-secreto-9"));
    assert!(tudo.contains("token=••••"));
    assert_eq!(mascarar("Bearer abc123"), "Bearer ••••");
    assert!(!mascarar("maria@exemplo.com").contains("maria@exemplo.com"));
}

#[test]
fn parse_e_erros() {
    let cartoes = parse_cartoes(
        "{\"texto\":\"Ideia um\",\"autor\":\"lia\",\"tema\":\"verde\",\"votos\":3}\n\
         # comentário\n\n{\"texto\":\"Ideia dois\"}\n",
    )
    .unwrap();
    assert_eq!(cartoes.len(), 2);
    assert_eq!(cartoes[1].coluna, "ideias");
    assert!(parse_cartoes("").is_err());
    assert!(parse_cartoes("{\"autor\":\"lia\"}").is_err());
    assert!(parse_cartoes("não é json").is_err());
}

#[test]
fn quadro_sem_decisao_recomenda_fechar() {
    let cartoes =
        parse_cartoes("{\"texto\":\"Só uma ideia\",\"tema\":\"x\",\"votos\":1}").unwrap();
    let a = analisar(cartoes);
    assert!(a.recomendacoes.iter().any(|r| r.contains("decidido")));
}

#[test]
fn grafico_deterministico_com_temas() {
    let svg = grafico_svg(None);
    assert_eq!(svg, grafico_svg(None));
    assert!(svg.contains("ARA 250"));
    assert!(svg.contains("verde"));
    assert!(svg.ends_with("</svg>\n"));
}

#[test]
fn formatar_mostra_ranking_e_temas() {
    let texto = formatar(&demo());
    assert!(texto.contains("índice de consenso 49/100"));
    assert!(texto.contains("14 votos · Horta comunitária"));
    assert!(texto.contains("c10 → verde"));
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_pagina_demo_e_post() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || ara250::web::servir_em(listener));

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"));
    assert!(health.contains("\"agente\":\"ara250\""));
    assert!(health.contains("\"porta\":2500"));

    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Quadros"));
    assert!(pagina.contains("postit"));

    let demo_api = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo_api.contains("\"indice_consenso\":49"));

    let corpo = "{\"texto\":\"Nova ideia\",\"tema\":\"verde\",\"votos\":2}";
    let post = pedir(
        porta,
        &format!(
            "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("200 OK"));
    assert!(post.contains("\"total\":1"));

    let invalido = pedir(
        porta,
        "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\n{}",
    );
    assert!(invalido.contains("400"));
}
