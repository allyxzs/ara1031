# ARA 1031 — Guía de Biodiversidad

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="ARA 1031 logo">

> Un sendero interpretativo desde las lecturas del sitio hasta el próximo paso práctico.

## Qué hace

- Puntúa cinco acciones prácticas — **plantación nativa, corredor de hábitat, apoyo a polinizadores, franja ribereña, monitoreo** — por prioridad, esfuerzo e impacto.
- Tu objetivo principal (hábitat, polinización o agua) refuerza las paradas correspondientes del sendero.
- Cada parada trae un primer paso concreto; los controles recorren el sendero de nuevo vía la API local.
- Interfaz trilingüe (inglés por defecto, portugués, español) con preferencia guardada.

## Demo determinista

![Interfaz](assets/print.png)

Salida de la demo (real, de `./bin/ara{n} demo`):

```text
Biodiversity Guide demo (fictional site, fixed reference): first trail stop riparian
{"input":{"areaHa":12.5,"nativeCoverPct":28,"waterDistanceM":180,"connectivityPct":35,"pollinatorPct":40,"goal":"habitat"},"actions":[{"code":"riparian","priority":76,"effort":63,"impact":83},{"code":"native_planting","priority":75,"effort":48,"impact":84},{"code":"corridor","priority":70,"effort":75,"impact":79},{"code":"monitoring","priority":56,"effort":20,"impact":55},{"code":"pollinators","priority":48,"effort":31,"impact":69}],"topAction":"riparian"}
```

## Gráfico generado por el código

![grafico](assets/grafico.svg)

## Cómo ejecutar

Abre la interfaz (inglés por defecto; selector EN/PT/ES, preferencia guardada):

```sh
make serve        # http://127.0.0.1:10310
```

Línea de comando:

```sh
./bin/ara1031 demo
./bin/ara1031 orientar exemplo/local-exemplo.json
./bin/ara1031 grafico assets/grafico.svg
./bin/ara1031 --version
```

Escrito en Rust (solo biblioteca estándar, sin crates externas). Entrada de ejemplo (`exemplo/local-exemplo.json`):

```json
{
  "areaHa": 12.5,
  "nativeCoverPct": 28,
  "waterDistanceM": 180,
  "connectivityPct": 35,
  "pollinatorPct": 40,
  "goal": "habitat"
}
```

## API JSON local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | Vida + agente/puerto |
| `GET /api/demo` | Sendero de la demo (sitio ficticio) |
| `POST /api/orientar` | Sendero de decisión para el sitio JSON anterior |

## Pruebas

```sh
make check
```

`make check` ejecuta la suite completa (incluidas las comprobaciones trilingües: diccionarios EN/PT/ES con claves idénticas, selector + preferencia guardada y los tres README), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el comando principal con el ejemplo. Funciona sin conexión, solo biblioteca estándar.

## Privacidad

Se ejecuta solo en `127.0.0.1:10310`. Sin red externa, sin CDN, sin telemetría, sin cuenta. Tus datos nunca salen de esta máquina; la demo usa datos ficticios fijos y una fecha de referencia fija.

## Límites honestos

Heurística de orientación, no un diseño ecológico: la elección de especies, los anchos legales de franja de protección, los permisos y los planes de plantación exigen conocimiento local de plantas nativas y, cuando aplique, profesionales habilitados y reglas oficiales. Las prioridades comparan opciones para un sitio; no garantizan resultados ecológicos.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
