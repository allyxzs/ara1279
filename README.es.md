<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1279" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1279" width="120"></p>

# ARA 1279 — Simulador de Capacitación Interna

**Arrastra los deslizadores de escenario y mira costo, beneficio, ROI y payback de la capacitación recalcularse en vivo — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1279/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1279 prueba escenarios y costos de capacitación interna antes de comprometer presupuesto. A partir de participantes, horas de capacitación, costo del facilitador, materiales, plataforma, costo por hora medio de los participantes, ganancia de productividad esperada y duración del efecto, calcula costo total, costo por persona, beneficio estimado, beneficio neto, ROI y payback en meses — en tres variantes lado a lado: conservador, base y optimista.

- Deslizadores de escenario como componente héroe, recalculando en vivo (JS que refleja el núcleo Rust, con botón para verificar vía API local)
- Composición del costo: facilitador, materiales, plataforma y tiempo de los participantes (costo de oportunidad)
- Variantes conservadora (costos directos +15%, ganancia ×0,6, efecto ×0,75) y optimista (costos directos −10%, ganancia ×1,4, efecto ×1,25) junto al caso base
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1279](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo calcula

- Costo total = facilitador (horas × costo/hora) + materiales (participantes × por persona) + plataforma + tiempo de los participantes (participantes × horas × costo por hora)
- Beneficio mensual = participantes × horas de trabajo por mes × costo por hora del participante × ganancia de productividad %
- Beneficio estimado = beneficio mensual × meses de efecto; ROI = (beneficio − costo) / costo; payback = costo total / beneficio mensual

Los valores monetarios usan una unidad genérica de tu elección; nada se convierte.

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, cero crates)

```bash
./bin/ara1279 demo
./bin/ara1279 demo --lang es
./bin/ara1279 simulate exemplo/treinamento.json
./bin/ara1279 grafico assets/grafico.svg
./bin/ara1279 serve   # http://127.0.0.1:12790
make check
```

## Demo determinista

Datos ficticios fijos (fecha de referencia 2026-12-17), totalmente sin conexión:

```text
ARA 1279 — Simulador de Capacitación Interna (demo, 2026-12-17)
Customer support onboarding — participantes × horas 24 × 16h · gain 3.0% · effect 9 mo
- conservador   costo total   20526.00 · costo por persona    855.25 · beneficio estimado   17729.28 · beneficio neto   -2796.72 · ROI   -13.6% · payback (meses) 7.81 · marginal
- base          costo total   19752.00 · costo por persona    823.00 · beneficio estimado   39398.40 · beneficio neto   19646.40 · ROI    99.5% · payback (meses) 4.51 · positive
- optimista     costo total   19236.00 · costo por persona    801.50 · beneficio estimado   68947.20 · beneficio neto   49711.20 · ROI   258.4% · payback (meses) 3.14 · strong
facilitador / materiales / plataforma / tiempo: 2880.00 / 1080.00 / 1200.00 / 14592.00
```

## Ejemplo de entrada

Mira [`exemplo/treinamento.json`](exemplo/treinamento.json):

```json
{"name": "Customer support onboarding", "participants": 24, "hours": 16, "facilitator_rate": 180, "materials_per_person": 45, "platform_total": 1200, "participant_hourly": 38, "productivity_gain_pct": 3, "effect_months": 9, "hours_per_month": 160}
```

Campos opcionales: `name`, `materials_per_person`, `platform_total`, `hours_per_month` (predeterminado 160).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1279","porta":12790}` |
| GET | `/api/demo` | simulación determinista de la demo |
| POST | `/api/simulate` | simula un objeto de escenario (mira el ejemplo) |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

Las pruebas cubren la matemática del núcleo, el orden de los escenarios, validación, análisis JSON, determinismo del gráfico y la página/READMEs trilingües (mismo conjunto de claves i18n en EN/PT/ES).

## Privacidad

Corre solo en `127.0.0.1:12790`, sin conexión, sin telemetría, sin CDN y sin nube. Tus números de salario y capacitación nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Son estimaciones a partir de supuestos que ingresas, no un pronóstico: la ganancia de productividad, su duración y el valor del tiempo de los participantes valen lo que valen tus entradas, y el modelo ignora impuestos, rotación, curva de aprendizaje y retornos decrecientes. No sustituye la planificación financiera o de RR. HH. profesional — valida ganancias, costos y duración del efecto con tus equipos de finanzas y personas antes de decidir.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
