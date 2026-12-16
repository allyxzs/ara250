//! JSON mínimo (só stdlib): objetos planos de texto/número/bool e escape.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Texto(String),
    Numero(f64),
    Bool(bool),
}

impl Valor {
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

/// Analisa um objeto JSON plano: {"k":"v","n":1,"b":true}.
pub fn parse_objeto(linha: &str) -> Result<BTreeMap<String, Valor>, String> {
    let chars: Vec<char> = linha.trim().chars().collect();
    let mut i = 0usize;
    let pular = |i: &mut usize| {
        while *i < chars.len() && chars[*i].is_whitespace() {
            *i += 1;
        }
    };
    fn ler_texto(chars: &[char], i: &mut usize) -> Result<String, String> {
        if *i >= chars.len() || chars[*i] != '"' {
            return Err(format!("esperado texto na posição {}", i));
        }
        *i += 1;
        let mut s = String::new();
        while *i < chars.len() {
            match chars[*i] {
                '"' => {
                    *i += 1;
                    return Ok(s);
                }
                '\\' => {
                    *i += 1;
                    if *i >= chars.len() {
                        break;
                    }
                    match chars[*i] {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'u' => {
                            let hex: String =
                                chars.iter().skip(*i + 1).take(4).collect();
                            let codigo =
                                u32::from_str_radix(&hex, 16).unwrap_or(0xfffd);
                            s.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                            *i += 4;
                        }
                        outro => s.push(outro),
                    }
                    *i += 1;
                }
                c => {
                    s.push(c);
                    *i += 1;
                }
            }
        }
        Err("texto não fechado".to_string())
    }

    pular(&mut i);
    if i >= chars.len() || chars[i] != '{' {
        return Err("esperado '{' no início do objeto".to_string());
    }
    i += 1;
    let mut mapa = BTreeMap::new();
    loop {
        pular(&mut i);
        if i < chars.len() && chars[i] == '}' {
            break;
        }
        let chave = ler_texto(&chars, &mut i)?;
        pular(&mut i);
        if i >= chars.len() || chars[i] != ':' {
            return Err(format!("esperado ':' após a chave {chave}"));
        }
        i += 1;
        pular(&mut i);
        let valor = if i < chars.len() && chars[i] == '"' {
            Valor::Texto(ler_texto(&chars, &mut i)?)
        } else if chars[i..].starts_with(&['t', 'r', 'u', 'e']) {
            i += 4;
            Valor::Bool(true)
        } else if chars[i..].starts_with(&['f', 'a', 'l', 's', 'e']) {
            i += 5;
            Valor::Bool(false)
        } else {
            let inicio = i;
            while i < chars.len()
                && (chars[i].is_ascii_digit() || matches!(chars[i], '-' | '.' | 'e' | 'E' | '+'))
            {
                i += 1;
            }
            let bruto: String = chars[inicio..i].iter().collect();
            Valor::Numero(
                bruto
                    .parse::<f64>()
                    .map_err(|_| format!("número inválido: {bruto}"))?,
            )
        };
        mapa.insert(chave, valor);
        pular(&mut i);
        if i < chars.len() && chars[i] == ',' {
            i += 1;
        } else if i < chars.len() && chars[i] == '}' {
            break;
        } else {
            return Err(format!("esperado ',' ou '}}' na posição {i}"));
        }
    }
    Ok(mapa)
}
