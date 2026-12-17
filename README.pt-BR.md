# ARA 1031 — Guia de Biodiversidade

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="ARA 1031 logo">

> Uma trilha interpretativa das leituras do local até o próximo passo prático.

## O que faz

- Pontua cinco ações práticas — **plantio nativo, corredor de habitat, apoio a polinizadores, faixa ripária, monitoramento** — por prioridade, esforço e impacto.
- Seu objetivo principal (habitat, polinização ou água) reforça as paradas correspondentes da trilha.
- Cada parada traz um primeiro passo concreto; os controles percorrem a trilha de novo pela API local.
- Interface trilíngue (inglês padrão, português, espanhol) com preferência salva.

## Demo determinística

![Interface](assets/print.png)

Saída da demo (real, de `./bin/ara{n} demo`):

```text
Biodiversity Guide demo (fictional site, fixed reference): first trail stop riparian
{"input":{"areaHa":12.5,"nativeCoverPct":28,"waterDistanceM":180,"connectivityPct":35,"pollinatorPct":40,"goal":"habitat"},"actions":[{"code":"riparian","priority":76,"effort":63,"impact":83},{"code":"native_planting","priority":75,"effort":48,"impact":84},{"code":"corridor","priority":70,"effort":75,"impact":79},{"code":"monitoring","priority":56,"effort":20,"impact":55},{"code":"pollinators","priority":48,"effort":31,"impact":69}],"topAction":"riparian"}
```

## Gráfico gerado pelo código

![grafico](assets/grafico.svg)

## Como rodar

Abra a interface (inglês por padrão; seletor EN/PT/ES, preferência salva):

```sh
make serve        # http://127.0.0.1:10310
```

Linha de comando:

```sh
./bin/ara1031 demo
./bin/ara1031 orientar exemplo/local-exemplo.json
./bin/ara1031 grafico assets/grafico.svg
./bin/ara1031 --version
```

Escrito em Rust (só biblioteca padrão, sem crates externas). Entrada de exemplo (`exemplo/local-exemplo.json`):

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

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | Vida + agente/porta |
| `GET /api/demo` | Trilha da demo (local fictício) |
| `POST /api/orientar` | Trilha de decisão para o local JSON acima |

## Testes

```sh
make check
```

`make check` roda a suíte completa (incluindo as checagens trilíngues: dicionários EN/PT/ES com chaves idênticas, seletor + preferência salva e os três READMEs), regenera o gráfico e confere byte a byte, e roda a demo e o comando principal no exemplo. Funciona offline, só biblioteca padrão.

## Privacidade

Roda só em `127.0.0.1:10310`. Sem rede externa, sem CDN, sem telemetria, sem conta. Seus dados nunca saem desta máquina; a demo usa dados fictícios fixos e data de referência fixa.

## Limites honestos

Heurística de orientação, não projeto ecológico: escolha de espécies, larguras legais de faixa de proteção, licenças e planos de plantio exigem conhecimento local de plantas nativas e, quando aplicável, profissionais habilitados e regras oficiais. As prioridades comparam opções para um local; não garantem resultados ecológicos.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
