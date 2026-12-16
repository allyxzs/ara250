//! Gráfico SVG determinístico: votos por tema em barras coloridas.
use crate::nucleo::{demo, Analise};

const CORES: &[&str] = &["#facc15", "#f472b6", "#38bdf8", "#a3e635", "#c084fc", "#fb923c"];

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg(analise: Option<&Analise>) -> String {
    let demo_a;
    let a = match analise {
        Some(a) => a,
        None => {
            demo_a = demo();
            &demo_a
        }
    };
    let maximo = a.temas.iter().map(|t| t.votos).max().unwrap_or(1).max(1);
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"880\" height=\"420\" viewBox=\"0 0 880 420\">\n");
    s.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#050505\"/>\n");
    s.push_str("<text x=\"40\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#ffffff\">ARA 250 · Quadros Colaborativos</text>\n");
    s.push_str("<text x=\"40\" y=\"82\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#d4d4d8\">votos por tema — agrupamento das ideias do grupo</text>\n");
    let mut y = 118;
    for (i, t) in a.temas.iter().enumerate() {
        let largura = (520 * t.votos / maximo).max(8);
        let cor = CORES[i % CORES.len()];
        s.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#ffffff\">{}</text>\n",
            y + 20,
            escapar(&t.nome)
        ));
        s.push_str(&format!(
            "<rect x=\"190\" y=\"{y}\" width=\"{largura}\" height=\"30\" rx=\"9\" fill=\"{cor}\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" font-weight=\"bold\" fill=\"#ffffff\">{} votos · {} cartões</text>\n",
            202 + largura,
            y + 21,
            t.votos,
            t.cartoes
        ));
        y += 48;
    }
    s.push_str(&format!(
        "<text x=\"40\" y=\"392\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#a3e635\">{} cartões · índice de consenso {}/100 · {} sem tema</text>\n",
        a.total, a.indice_consenso, a.sem_tema
    ));
    s.push_str("</svg>\n");
    s
}
