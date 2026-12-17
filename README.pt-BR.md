<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1279" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1279" width="120"></p>

# ARA 1279 — Simulador de Treinamento Interno

**Arraste os sliders de cenário e veja custo, benefício, ROI e payback do treinamento recalcularem ao vivo — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1279/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1279 testa cenários e custos de treinamento interno antes de comprometer orçamento. A partir de participantes, horas de treinamento, custo do facilitador, materiais, plataforma, custo-hora médio dos participantes, ganho de produtividade esperado e duração do efeito, calcula custo total, custo por pessoa, benefício estimado, benefício líquido, ROI e payback em meses — em três variantes lado a lado: conservador, base e otimista.

- Sliders de cenário como componente-herói, recalculando ao vivo (JS espelhando o núcleo Rust, com botão para conferir via API local)
- Composição do custo: facilitador, materiais, plataforma e tempo dos participantes (custo de oportunidade)
- Variantes conservadora (custos diretos +15%, ganho ×0,6, efeito ×0,75) e otimista (custos diretos −10%, ganho ×1,4, efeito ×1,25) ao lado do caso base
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1279](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como calcula

- Custo total = facilitador (horas × custo/hora) + materiais (participantes × por pessoa) + plataforma + tempo dos participantes (participantes × horas × custo-hora)
- Benefício mensal = participantes × horas de trabalho por mês × custo-hora do participante × ganho de produtividade %
- Benefício estimado = benefício mensal × meses de efeito; ROI = (benefício − custo) / custo; payback = custo total / benefício mensal

Os valores monetários usam uma unidade genérica da sua escolha; nada é convertido.

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, zero crates)

```bash
./bin/ara1279 demo
./bin/ara1279 demo --lang pt
./bin/ara1279 simulate exemplo/treinamento.json
./bin/ara1279 grafico assets/grafico.svg
./bin/ara1279 serve   # http://127.0.0.1:12790
make check
```

## Demo determinística

Dados fictícios fixos (data de referência 2026-12-17), totalmente offline:

```text
ARA 1279 — Simulador de Treinamento Interno (demo, 2026-12-17)
Customer support onboarding — participantes × horas 24 × 16h · gain 3.0% · effect 9 mo
- conservador   custo total   20526.00 · custo por pessoa    855.25 · benefício estimado   17729.28 · benefício líquido   -2796.72 · ROI   -13.6% · payback (meses) 7.81 · marginal
- base          custo total   19752.00 · custo por pessoa    823.00 · benefício estimado   39398.40 · benefício líquido   19646.40 · ROI    99.5% · payback (meses) 4.51 · positive
- otimista      custo total   19236.00 · custo por pessoa    801.50 · benefício estimado   68947.20 · benefício líquido   49711.20 · ROI   258.4% · payback (meses) 3.14 · strong
facilitador / materiais / plataforma / tempo: 2880.00 / 1080.00 / 1200.00 / 14592.00
```

## Exemplo de entrada

Veja [`exemplo/treinamento.json`](exemplo/treinamento.json):

```json
{"name": "Customer support onboarding", "participants": 24, "hours": 16, "facilitator_rate": 180, "materials_per_person": 45, "platform_total": 1200, "participant_hourly": 38, "productivity_gain_pct": 3, "effect_months": 9, "hours_per_month": 160}
```

Campos opcionais: `name`, `materials_per_person`, `platform_total`, `hours_per_month` (padrão 160).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1279","porta":12790}` |
| GET | `/api/demo` | simulação determinística da demo |
| POST | `/api/simulate` | simula um objeto de cenário (veja o exemplo) |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

Os testes cobrem a matemática do núcleo, a ordem dos cenários, validação, parsing JSON, determinismo do gráfico e a página/READMEs trilíngues (mesmo conjunto de chaves i18n em EN/PT/ES).

## Privacidade

Roda só em `127.0.0.1:12790`, offline, sem telemetria, sem CDN e sem nuvem. Seus números de salário e treinamento nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

São estimativas a partir de premissas que você informa, não uma previsão: o ganho de produtividade, sua duração e o valor do tempo dos participantes só valem o quanto valem suas entradas, e o modelo ignora impostos, rotatividade, curva de aprendizado e retornos decrescentes. Não substitui planejamento financeiro ou de RH profissional — valide ganhos, custos e duração do efeito com suas equipes de finanças e pessoas antes de decidir.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
