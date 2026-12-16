# ARA 250 — Quadros Colaborativos

![Demonstração do ARA 250](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: post-its coloridos sobre fundo preto">

**Ideias visuais construídas em grupo — o quadro de post-its da turma,
organizado e votado sem sair da sua máquina.**

O ARA 250 recebe os cartões do quadro (um JSON por linha: texto,
autor, tema, coluna e votos) e devolve o retrato da construção
coletiva: **agrupamento por tema**, fluxo entre as colunas
`ideias → discutindo → decidido`, ranking dos mais votados, cartões
duplicados, sugestão de tema para quem ficou sem grupo,
palavras-chave e um índice de consenso de 0 a 100. É Rust só com
biblioteca padrão, zero crates externas.

> **Ressalva honesta:** o índice de consenso é uma leitura do quadro
> (concentração de votos + decisões fechadas − duplicados e cartões
> sem tema), não uma decisão pelo grupo. Quem decide continua sendo
> a turma — o agente só mostra onde o consenso já se formou.

## O que ele faz

- **Agrupamento por tema** — cartões e votos por tema, do mais votado
  ao menos votado.
- **Colunas do quadro** — quantas ideias estão em `ideias`,
  `discutindo` e `decidido`.
- **Ranking** — os 5 cartões mais votados, com autor e coluna.
- **Duplicados** — textos iguais (ignorando caixa, acentos e
  pontuação) para fundir antes da próxima votação.
- **Sugestão de tema** — cartão sem tema cuja palavra casa com um
  tema existente ganha uma sugestão de agrupamento.
- **Segredos mascarados** — `token=••••`, `Bearer ••••`, e-mails e
  números longos nunca aparecem por inteiro em saída, UI ou log.

## Formato de entrada (JSONL, um cartão por linha)

```json
{"id":"c1","texto":"Horta comunitária","autor":"lia","tema":"verde","coluna":"decidido","votos":14}
{"id":"c2","texto":"Cinema ao ar livre","autor":"gabi","tema":"cultura","coluna":"discutindo","votos":12}
```

Veja o arquivo completo em `exemplo/quadro-exemplo.jsonl`.

## Demonstração (valores conferidos)

```console
$ ./bin/ara250 demo
ARA 250 · Quadros Colaborativos — 12 cartões · índice de consenso 49/100

Temas (agrupamento):
  verde — 4 cartões · 38 votos
  cultura — 3 cartões · 28 votos
  segurança — 2 cartões · 18 votos
  organização — 1 cartão · 4 votos
  (sem tema) — 2 cartões

Colunas: ideias 6 · discutindo 3 · decidido 3

Mais votados:
  14 votos · Horta comunitária no terreno da esquina (lia, decidido)
  13 votos · Iluminação nova no caminho da escola (seu antonio, decidido)
  12 votos · Cinema ao ar livre na praça (gabi, discutindo)
  11 votos · Mutirão de plantio no primeiro sábado (rafa, discutindo)
  10 votos · Mapa de pontos de coleta seletiva (gabi, discutindo)

Duplicados:
  c1, c8 → horta comunitaria no terreno da esquina

Sugestões de tema:
  c10 → verde

Palavras-chave: comunitaria (2), esquina (2), horta (2), mudas (2), terreno (2), associacao (1), biblioteca (1), bicicletas (1)

Recomendações:
  - Fundir 1 grupo(s) de cartões duplicados antes de votar de novo.
  - 2 cartão(ões) sem tema — agrupar para o quadro respirar.
  - Tema mais votado: verde (38 votos em 4 cartões).
```

A demo embutida (simulação local, data de referência 2026-12-16) é o
quadro de ideias do bairro: **12 cartões**, tema **verde** na frente
(38 votos em 4 cartões), 1 duplicado, 2 cartões sem tema e **índice
de consenso 49/100**.

![Interface: preto com gradiente colorido e post-its nas colunas](assets/print.png)

![Gráfico de votos por tema](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Nenhuma crate externa é baixada.

```bash
./bin/ara250 demo                                  # ensaio offline
./bin/ara250 analisar exemplo/quadro-exemplo.jsonl
./bin/ara250 grafico                               # regenera assets/grafico.svg
./bin/ara250 serve                                 # http://127.0.0.1:2500
./bin/ara250 --version
```

## Interface web

Preto com gradiente colorido (amarelo, rosa e azul nos cantos):
**post-its inclinados** nas três colunas do quadro, cada tema com sua
cor, e **pílulas de tema** no topo que filtram o quadro ao clicar.
Números grandes mostram consenso, cartões, temas e cartões sem tema.

## API JSON (local)

| Rota | O que devolve |
| --- | --- |
| `GET /api/health` | `{"ok": true, "agente": "ara250", "porta": 2500}` |
| `GET /api/demo` | análise completa do quadro fictício |
| `POST /api/analisar` | análise dos cartões JSONL enviados no corpo |

## Testes

```bash
make check   # cargo test + gráfico byte a byte + demo + exemplo
```

## Privacidade

Servidor só em `127.0.0.1:2500`, sem rede externa, sem CDN, sem
telemetria. Nenhum cartão sai da sua máquina; segredos na entrada são
mascarados antes de qualquer saída.

## Licença

MIT © 2026 allyxzs — veja `LICENSE`.
