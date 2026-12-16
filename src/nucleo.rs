//! Núcleo do ARA 250 — Quadros Colaborativos.
//! Ideias visuais construídas em grupo: cartões (post-its) com tema,
//! coluna e votos viram agrupamento por tema, ranking, duplicados,
//! palavras-chave e um índice de consenso. Tudo local e determinístico.
use crate::json::{parse_objeto, texto, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const AGENTE: &str = "ara250";
pub const PORTA: u16 = 2500;
pub const DATA_REFERENCIA: &str = "2026-12-16";

const PARADAS: &[&str] = &[
    "para", "com", "sem", "uma", "uns", "umas", "dos", "das", "que", "por",
    "mais", "como", "sobre", "entre", "cada", "isso", "esse", "essa", "este",
    "esta", "não", "nao", "ser", "ter", "aos", "nas", "nos", "pelo", "pela",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Cartao {
    pub id: String,
    pub texto: String,
    pub autor: String,
    pub tema: String,
    pub coluna: String,
    pub votos: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tema {
    pub nome: String,
    pub cartoes: usize,
    pub votos: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub total: usize,
    pub temas: Vec<Tema>,
    pub colunas: Vec<(String, usize)>,
    pub ranking: Vec<Cartao>,
    pub duplicados: Vec<(String, Vec<String>)>,
    pub palavras_chave: Vec<(String, usize)>,
    pub sem_tema: usize,
    pub sugestoes: Vec<(String, String)>, // (cartão, tema sugerido)
    pub autores: Vec<(String, usize)>,
    pub indice_consenso: i64,
    pub recomendacoes: Vec<String>,
    pub cartoes: Vec<Cartao>,
}

/// Mascara segredos (token=…, Bearer …, e-mails, números longos).
pub fn mascarar(entrada: &str) -> String {
    let mut saida = String::new();
    for palavra in entrada.split_whitespace() {
        let minuscula = palavra.to_lowercase();
        let pos_segredo = ["token=", "senha=", "password=", "segredo=", "api_key="]
            .iter()
            .filter_map(|p| minuscula.find(p).map(|pos| pos + p.len() - 1))
            .min();
        let mascarada = if let Some(corte) = pos_segredo {
            format!("{}=••••", &palavra[..corte])
        } else if minuscula == "bearer" {
            palavra.to_string()
        } else if palavra.contains('@') && palavra.contains('.') {
            let inicial = palavra.chars().next().unwrap_or('•');
            format!("{inicial}•••@•••")
        } else if palavra.len() >= 9 && palavra.chars().all(|c| c.is_ascii_digit()) {
            "••••".to_string()
        } else {
            palavra.to_string()
        };
        if !saida.is_empty() {
            saida.push(' ');
        }
        saida.push_str(&mascarada);
    }
    // Bearer <segredo>: mascara a palavra seguinte.
    let mut partes: Vec<String> = saida.split(' ').map(|s| s.to_string()).collect();
    for i in 0..partes.len().saturating_sub(1) {
        if partes[i].eq_ignore_ascii_case("bearer") {
            partes[i + 1] = "••••".to_string();
        }
    }
    partes.join(" ")
}

fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            c if c.is_alphanumeric() || c.is_whitespace() => c,
            _ => ' ',
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn parse_cartoes(conteudo: &str) -> Result<Vec<Cartao>, String> {
    let mut cartoes = Vec::new();
    for (n, linha) in conteudo.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let obj = parse_objeto(linha)
            .map_err(|e| format!("linha {}: {e}", n + 1))?;
        let pegar = |chave: &str| {
            obj.get(chave).and_then(Valor::texto).unwrap_or("").trim().to_string()
        };
        let texto_cartao = pegar("texto");
        if texto_cartao.is_empty() {
            return Err(format!("linha {}: cartão sem texto", n + 1));
        }
        let coluna = pegar("coluna");
        cartoes.push(Cartao {
            id: {
                let id = pegar("id");
                if id.is_empty() { format!("c{}", cartoes.len() + 1) } else { id }
            },
            texto: mascarar(&texto_cartao),
            autor: mascarar(&{
                let a = pegar("autor");
                if a.is_empty() { "anônimo".to_string() } else { a }
            }),
            tema: mascarar(&pegar("tema")),
            coluna: if coluna.is_empty() { "ideias".to_string() } else { coluna },
            votos: obj.get("votos").and_then(Valor::numero).unwrap_or(0.0) as i64,
        });
    }
    if cartoes.is_empty() {
        return Err("nenhum cartão encontrado".to_string());
    }
    Ok(cartoes)
}

pub fn analisar(cartoes: Vec<Cartao>) -> Analise {
    let total = cartoes.len();
    let mut por_tema: BTreeMap<String, (usize, i64)> = BTreeMap::new();
    let mut por_coluna: BTreeMap<String, usize> = BTreeMap::new();
    let mut por_autor: BTreeMap<String, usize> = BTreeMap::new();
    let mut por_texto: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut frequencia: BTreeMap<String, usize> = BTreeMap::new();
    let mut sem_tema = 0usize;

    for c in &cartoes {
        if c.tema.is_empty() {
            sem_tema += 1;
        } else {
            let e = por_tema.entry(c.tema.clone()).or_default();
            e.0 += 1;
            e.1 += c.votos;
        }
        *por_coluna.entry(c.coluna.clone()).or_default() += 1;
        *por_autor.entry(c.autor.clone()).or_default() += 1;
        por_texto.entry(normalizar(&c.texto)).or_default().push(c.id.clone());
        for palavra in normalizar(&c.texto).split_whitespace() {
            if palavra.len() >= 4 && !PARADAS.contains(&palavra) {
                *frequencia.entry(palavra.to_string()).or_default() += 1;
            }
        }
    }

    let mut temas: Vec<Tema> = por_tema
        .iter()
        .map(|(nome, (n, v))| Tema { nome: nome.clone(), cartoes: *n, votos: *v })
        .collect();
    temas.sort_by(|a, b| b.votos.cmp(&a.votos).then(a.nome.cmp(&b.nome)));

    let ordem_coluna = ["ideias", "discutindo", "decidido"];
    let mut colunas: Vec<(String, usize)> = por_coluna.into_iter().collect();
    colunas.sort_by_key(|(nome, _)| {
        ordem_coluna.iter().position(|c| c == nome).unwrap_or(99)
    });

    let mut ranking = cartoes.clone();
    ranking.sort_by(|a, b| b.votos.cmp(&a.votos).then(a.id.cmp(&b.id)));
    ranking.truncate(5);

    let duplicados: Vec<(String, Vec<String>)> = por_texto
        .into_iter()
        .filter(|(_, ids)| ids.len() > 1)
        .collect();

    let mut palavras_chave: Vec<(String, usize)> = frequencia.into_iter().collect();
    palavras_chave.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    palavras_chave.truncate(8);

    // Sugestão de tema: cartão sem tema cuja palavra casa com um tema existente.
    let mut sugestoes = Vec::new();
    for c in cartoes.iter().filter(|c| c.tema.is_empty()) {
        let norm = normalizar(&c.texto);
        if let Some(t) = temas.iter().find(|t| {
            normalizar(&t.nome)
                .split_whitespace()
                .any(|p| p.len() >= 4 && norm.contains(p))
        }) {
            sugestoes.push((c.id.clone(), t.nome.clone()));
        }
    }

    let mut autores: Vec<(String, usize)> = por_autor.into_iter().collect();
    autores.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let votos_total: i64 = cartoes.iter().map(|c| c.votos).sum();
    let votos_topo: i64 = ranking.iter().take(3).map(|c| c.votos).sum();
    let decididos = colunas
        .iter()
        .find(|(n, _)| n == "decidido")
        .map(|(_, n)| *n)
        .unwrap_or(0);
    let mut indice = 40i64;
    if votos_total > 0 {
        indice += (40 * votos_topo / votos_total).min(40);
    }
    indice += (20 * decididos as i64 / total.max(1) as i64).min(20);
    indice -= (duplicados.len() as i64 * 5).min(15);
    indice -= (sem_tema as i64 * 3).min(12);
    let indice_consenso = indice.clamp(0, 100);

    let mut recomendacoes = Vec::new();
    if !duplicados.is_empty() {
        recomendacoes.push(format!(
            "Fundir {} grupo(s) de cartões duplicados antes de votar de novo.",
            duplicados.len()
        ));
    }
    if sem_tema > 0 {
        recomendacoes.push(format!(
            "{sem_tema} cartão(ões) sem tema — agrupar para o quadro respirar."
        ));
    }
    if decididos == 0 {
        recomendacoes.push(
            "Nada chegou à coluna 'decidido': fechem ao menos uma ideia.".to_string(),
        );
    }
    if let Some(topo) = temas.first() {
        recomendacoes.push(format!(
            "Tema mais votado: {} ({} votos em {} cartões).",
            topo.nome, topo.votos, topo.cartoes
        ));
    }
    if recomendacoes.is_empty() {
        recomendacoes.push("Quadro saudável: temas claros e decisões registradas.".into());
    }

    Analise {
        total,
        temas,
        colunas,
        ranking,
        duplicados,
        palavras_chave,
        sem_tema,
        sugestoes,
        autores,
        indice_consenso,
        recomendacoes,
        cartoes,
    }
}

pub fn demo_cartoes() -> Vec<Cartao> {
    let bruto = "\
{\"id\":\"c1\",\"texto\":\"Horta comunitária no terreno da esquina\",\"autor\":\"lia\",\"tema\":\"verde\",\"coluna\":\"decidido\",\"votos\":14}
{\"id\":\"c2\",\"texto\":\"Mutirão de plantio no primeiro sábado\",\"autor\":\"rafa\",\"tema\":\"verde\",\"coluna\":\"discutindo\",\"votos\":11}
{\"id\":\"c3\",\"texto\":\"Cinema ao ar livre na praça\",\"autor\":\"gabi\",\"tema\":\"cultura\",\"coluna\":\"discutindo\",\"votos\":12}
{\"id\":\"c4\",\"texto\":\"Clube de leitura na biblioteca\",\"autor\":\"bento\",\"tema\":\"cultura\",\"coluna\":\"ideias\",\"votos\":7}
{\"id\":\"c5\",\"texto\":\"Feira de trocas de livros e mudas\",\"autor\":\"lia\",\"tema\":\"cultura\",\"coluna\":\"ideias\",\"votos\":9}
{\"id\":\"c6\",\"texto\":\"Iluminação nova no caminho da escola\",\"autor\":\"seu antonio\",\"tema\":\"segurança\",\"coluna\":\"decidido\",\"votos\":13}
{\"id\":\"c7\",\"texto\":\"Ronda de vizinhos no fim da tarde\",\"autor\":\"rafa\",\"tema\":\"segurança\",\"coluna\":\"ideias\",\"votos\":5}
{\"id\":\"c8\",\"texto\":\"Horta comunitária no terreno da esquina!\",\"autor\":\"gabi\",\"tema\":\"verde\",\"coluna\":\"ideias\",\"votos\":3}
{\"id\":\"c9\",\"texto\":\"Oficina de conserto de bicicletas\",\"autor\":\"bento\",\"tema\":\"\",\"coluna\":\"ideias\",\"votos\":8}
{\"id\":\"c10\",\"texto\":\"Verde nas calçadas com mudas nativas\",\"autor\":\"lia\",\"tema\":\"\",\"coluna\":\"ideias\",\"votos\":6}
{\"id\":\"c11\",\"texto\":\"Chave do galpão fica com a associação (token=exemplo-secreto-9)\",\"autor\":\"rafa\",\"tema\":\"organização\",\"coluna\":\"decidido\",\"votos\":4}
{\"id\":\"c12\",\"texto\":\"Mapa de pontos de coleta seletiva\",\"autor\":\"gabi\",\"tema\":\"verde\",\"coluna\":\"discutindo\",\"votos\":10}
";
    parse_cartoes(bruto).expect("demo válida")
}

pub fn demo() -> Analise {
    analisar(demo_cartoes())
}

pub fn formatar(a: &Analise) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "ARA 250 · Quadros Colaborativos — {} cartões · índice de consenso {}/100\n\n",
        a.total, a.indice_consenso
    ));
    s.push_str("Temas (agrupamento):\n");
    for t in &a.temas {
        s.push_str(&format!(
            "  {} — {} {} · {} votos\n",
            t.nome,
            t.cartoes,
            if t.cartoes == 1 { "cartão" } else { "cartões" },
            t.votos
        ));
    }
    if a.sem_tema > 0 {
        s.push_str(&format!("  (sem tema) — {} cartões\n", a.sem_tema));
    }
    s.push_str("\nColunas: ");
    s.push_str(
        &a.colunas
            .iter()
            .map(|(n, q)| format!("{n} {q}"))
            .collect::<Vec<_>>()
            .join(" · "),
    );
    s.push_str("\n\nMais votados:\n");
    for c in &a.ranking {
        s.push_str(&format!(
            "  {} votos · {} ({}, {})\n",
            c.votos, c.texto, c.autor, c.coluna
        ));
    }
    if !a.duplicados.is_empty() {
        s.push_str("\nDuplicados:\n");
        for (texto_dup, ids) in &a.duplicados {
            s.push_str(&format!("  {} → {}\n", ids.join(", "), texto_dup));
        }
    }
    if !a.sugestoes.is_empty() {
        s.push_str("\nSugestões de tema:\n");
        for (id, tema) in &a.sugestoes {
            s.push_str(&format!("  {id} → {tema}\n"));
        }
    }
    s.push_str("\nPalavras-chave: ");
    s.push_str(
        &a.palavras_chave
            .iter()
            .map(|(p, n)| format!("{p} ({n})"))
            .collect::<Vec<_>>()
            .join(", "),
    );
    s.push_str("\n\nRecomendações:\n");
    for r in &a.recomendacoes {
        s.push_str(&format!("  - {r}\n"));
    }
    s.trim_end().to_string()
}

pub fn analise_json(a: &Analise) -> String {
    let cartao_json = |c: &Cartao| {
        format!(
            "{{\"id\":{},\"texto\":{},\"autor\":{},\"tema\":{},\"coluna\":{},\"votos\":{}}}",
            texto(&c.id),
            texto(&c.texto),
            texto(&c.autor),
            texto(&c.tema),
            texto(&c.coluna),
            c.votos
        )
    };
    let temas: Vec<String> = a
        .temas
        .iter()
        .map(|t| {
            format!(
                "{{\"nome\":{},\"cartoes\":{},\"votos\":{}}}",
                texto(&t.nome),
                t.cartoes,
                t.votos
            )
        })
        .collect();
    let colunas: Vec<String> = a
        .colunas
        .iter()
        .map(|(n, q)| format!("{{\"nome\":{},\"cartoes\":{q}}}", texto(n)))
        .collect();
    let ranking: Vec<String> = a.ranking.iter().map(cartao_json).collect();
    let cartoes: Vec<String> = a.cartoes.iter().map(cartao_json).collect();
    let duplicados: Vec<String> = a
        .duplicados
        .iter()
        .map(|(t, ids)| {
            format!(
                "{{\"texto\":{},\"ids\":[{}]}}",
                texto(t),
                ids.iter().map(|i| texto(i)).collect::<Vec<_>>().join(",")
            )
        })
        .collect();
    let palavras: Vec<String> = a
        .palavras_chave
        .iter()
        .map(|(p, n)| format!("{{\"palavra\":{},\"vezes\":{n}}}", texto(p)))
        .collect();
    let sugestoes: Vec<String> = a
        .sugestoes
        .iter()
        .map(|(id, tema)| {
            format!("{{\"cartao\":{},\"tema\":{}}}", texto(id), texto(tema))
        })
        .collect();
    let recomendacoes: Vec<String> =
        a.recomendacoes.iter().map(|r| texto(r)).collect();
    format!(
        "{{\"agente\":\"ara250\",\"total\":{},\"indice_consenso\":{},\"sem_tema\":{},\
         \"temas\":[{}],\"colunas\":[{}],\"ranking\":[{}],\"cartoes\":[{}],\
         \"duplicados\":[{}],\"palavras_chave\":[{}],\"sugestoes\":[{}],\
         \"recomendacoes\":[{}]}}",
        a.total,
        a.indice_consenso,
        a.sem_tema,
        temas.join(","),
        colunas.join(","),
        ranking.join(","),
        cartoes.join(","),
        duplicados.join(","),
        palavras.join(","),
        sugestoes.join(","),
        recomendacoes.join(",")
    )
}
