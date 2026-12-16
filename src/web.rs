//! Página + servidor local do ARA 250 (só 127.0.0.1, só stdlib).
//! Preto com gradiente colorido: post-its inclinados no quadro,
//! pílulas de tema que filtram, números grandes de consenso.
use crate::nucleo::{analise_json, analisar, demo, parse_cartoes, AGENTE, PORTA};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 250 · Quadros Colaborativos</title>
<style>
:root{--texto:#fafafa;--suave:#c9c9d1}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:var(--texto);
background:radial-gradient(800px 420px at 8% -10%,rgba(250,204,21,.28),transparent),
radial-gradient(760px 460px at 55% -15%,rgba(244,114,182,.25),transparent),
radial-gradient(760px 460px at 98% -5%,rgba(56,189,248,.30),transparent),#050505;min-height:100vh}
header{display:flex;align-items:center;gap:16px;padding:26px 36px 4px;flex-wrap:wrap}
.logo{width:54px;height:54px;border-radius:14px;background:linear-gradient(135deg,#facc15,#f472b6 55%,#38bdf8);
display:grid;place-items:center;font-weight:900;font-size:21px;color:#111;transform:rotate(-4deg)}
h1{margin:0;font-size:30px}h1 span{background:linear-gradient(90deg,#facc15,#f472b6,#38bdf8);
-webkit-background-clip:text;background-clip:text;color:transparent}
.sub{color:var(--suave)}
nav{margin-left:auto;display:flex;gap:8px;flex-wrap:wrap}
.pilula{border:1px solid rgba(255,255,255,.3);background:rgba(255,255,255,.07);color:var(--texto);
border-radius:999px;padding:8px 16px;cursor:pointer;font-size:14px}
.pilula.ativa{background:#fafafa;color:#111;font-weight:700}
main{padding:20px 36px 40px;max-width:1280px;margin:auto}
.numeros{display:grid;grid-template-columns:repeat(4,1fr);gap:14px;margin-bottom:22px}
@media(max-width:820px){.numeros{grid-template-columns:repeat(2,1fr)}}
.num{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.16);
border-radius:20px;padding:16px;backdrop-filter:blur(8px)}
.num b{font-size:42px;display:block}.num span{color:var(--suave);font-size:13px}
.quadro{display:grid;grid-template-columns:repeat(3,1fr);gap:20px}
@media(max-width:900px){.quadro{grid-template-columns:1fr}}
.coluna{background:rgba(255,255,255,.045);border:1px dashed rgba(255,255,255,.22);
border-radius:24px;padding:18px;min-height:300px}
.coluna h3{margin:0 0 16px;text-transform:uppercase;letter-spacing:2px;font-size:14px;color:var(--suave)}
.postit{border-radius:4px 4px 18px 4px;padding:16px;margin-bottom:16px;color:#1c1917;
box-shadow:0 10px 22px rgba(0,0,0,.45);transition:transform .15s}
.postit:hover{transform:rotate(0deg) scale(1.03)!important}
.postit p{margin:0 0 10px;font-weight:600;line-height:1.4}
.postit .meta{font-size:12px;opacity:.75;display:flex;justify-content:space-between}
.postit .votos{font-weight:900}
footer{padding:0 36px 30px;color:var(--suave);font-size:13px;max-width:1280px;margin:auto}
</style></head><body>
<header><div class="logo">250</div>
<div><h1>Quadros <span>Colaborativos</span></h1>
<div class="sub">ideias visuais construídas em grupo · 127.0.0.1:2500 · tudo local</div></div>
<nav id="temas" aria-label="Temas"></nav></header>
<main><div class="numeros" id="numeros"></div><div class="quadro" id="quadro"></div></main>
<footer>ARA 250 roda só na sua máquina: o quadro não sai daqui e segredos
na entrada são mascarados antes de qualquer exibição.</footer>
<script>
const CORES=['#fde68a','#fbcfe8','#bae6fd','#d9f99d','#e9d5ff','#fed7aa'];
let dados=null, filtro='';
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function corDoTema(tema){ if(!tema) return '#e7e5e4';
  const i=dados.temas.findIndex(t=>t.nome===tema); return CORES[Math.max(0,i)%CORES.length]; }
function desenhar(){
  const colunas=['ideias','discutindo','decidido'];
  document.getElementById('quadro').innerHTML=colunas.map(col=>{
    const cartoes=dados.cartoes.filter(c=>c.coluna===col&&(!filtro||c.tema===filtro));
    return '<section class="coluna"><h3>'+col+' · '+cartoes.length+'</h3>'+
      cartoes.map((c,i)=>'<article class="postit" style="background:'+corDoTema(c.tema)+
        ';transform:rotate('+((i%3)-1)*1.6+'deg)"><p>'+esc(c.texto)+'</p>'+
        '<div class="meta"><span>'+esc(c.autor)+' · '+esc(c.tema||'sem tema')+'</span>'+
        '<span class="votos">▲ '+c.votos+'</span></div></article>').join('')+'</section>';
  }).join('');
  document.querySelectorAll('.pilula').forEach(p=>p.classList.toggle('ativa',p.dataset.tema===filtro));
}
function filtrar(tema){ filtro=(filtro===tema?'':tema); desenhar(); }
fetch('/api/demo').then(r=>r.json()).then(d=>{ dados=d;
  document.getElementById('temas').innerHTML=d.temas.map(t=>
    '<button class="pilula" data-tema="'+esc(t.nome)+'" onclick="filtrar(this.dataset.tema)">'+
    esc(t.nome)+' · '+t.votos+'</button>').join('');
  document.getElementById('numeros').innerHTML=
    '<div class="num"><b>'+d.indice_consenso+'</b><span>índice de consenso /100</span></div>'+
    '<div class="num"><b>'+d.total+'</b><span>cartões no quadro</span></div>'+
    '<div class="num"><b>'+d.temas.length+'</b><span>temas agrupados</span></div>'+
    '<div class="num"><b>'+d.sem_tema+'</b><span>sem tema (agrupar!)</span></div>';
  desenhar();
});
</script></body></html>
"#;

fn responder(fluxo: &mut std::net::TcpStream, codigo: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {codigo}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

/// Atende requisições no listener dado (testes usam porta efêmera).
pub fn servir_em(listener: TcpListener) {
    for conexao in listener.incoming() {
        let Ok(mut fluxo) = conexao else { continue };
        let mut buffer = [0u8; 65536];
        let lidos = fluxo.read(&mut buffer).unwrap_or(0);
        let pedido = String::from_utf8_lossy(&buffer[..lidos]).to_string();
        let mut partes = pedido.splitn(2, "\r\n\r\n");
        let cabecalho = partes.next().unwrap_or("");
        let corpo = partes.next().unwrap_or("");
        let linha = cabecalho.lines().next().unwrap_or("");
        let mut campos = linha.split_whitespace();
        let metodo = campos.next().unwrap_or("");
        let caminho = campos.next().unwrap_or("");
        match (metodo, caminho) {
            ("GET", "/") | ("GET", "/index.html") => {
                responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", PAGINA)
            }
            ("GET", "/api/health") => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &format!("{{\"ok\":true,\"agente\":\"{AGENTE}\",\"porta\":{PORTA}}}"),
            ),
            ("GET", "/api/demo") => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &analise_json(&demo()),
            ),
            ("POST", "/api/analisar") => match parse_cartoes(corpo) {
                Ok(cartoes) => responder(
                    &mut fluxo,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &analise_json(&analisar(cartoes)),
                ),
                Err(e) => responder(
                    &mut fluxo,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", crate::json::texto(&e)),
                ),
            },
            _ => responder(
                &mut fluxo,
                "404 Not Found",
                "application/json; charset=utf-8",
                "{\"erro\":\"rota não encontrada\"}",
            ),
        }
    }
}

pub fn serve(porta: u16) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui abrir 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 250 em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    servir_em(listener);
    Ok(())
}
