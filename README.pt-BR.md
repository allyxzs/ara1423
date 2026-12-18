# ARA 1423 · Orbit Transfer Calculator

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="logo">

**Transferências de Hohmann vs bielíptica, precificadas em delta-v e horas.**

![print](assets/print.png)

## O que faz

Precifica dois jeitos de trocar de órbita circular: a elipse de Hohmann de duas queimas e o desvio bielíptico de três, com tempos e veredito. LEO→GEO custa 3,85 km/s e 5,3 h via Hohmann; a bielíptica só vence em razões de raio enormes — aumente rb e r2 no quadro lima e veja a economia virar de sinal enquanto o relógio explode.

![chart](assets/grafico.svg)

## Demo (saída real)

```
$ ./bin/ara1423 demo
Orbit Transfer Calculator — LEO to GEO
hohmann_dv1_km_s: 2.3975
hohmann_dv2_km_s: 1.4565
hohmann_total_km_s: 3.8540
hohmann_time_h: 5.291
bielliptic_total_km_s: 4.2667
bielliptic_time_h: 53.973
v1_km_s: 7.6686
v2_km_s: 3.0747
saving_km_s: -0.4127
verdict: hohmann
```

## Como rodar

Só biblioteca padrão, zero dependências. O servidor escuta só em `127.0.0.1:14230`.

```sh
./bin/ara1423 demo                 # deterministic offline demo
./bin/ara1423 transfer exemplo/transfer.json
./bin/ara1423 serve                # http://127.0.0.1:14230  (EN/PT/ES selector)
make check                        # tests + chart diff + demo + example
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1423","porta":14230}`
- `GET /api/demo` → fixed demo input + result
- `POST /api/transfer` → JSON body with the input fields, JSON result with a `verdict` code

## Testes

Os testes cobrem a matemática central, a API HTTP e os três idiomas (dicionários EN/PT/ES com as mesmas chaves, READMEs linkados).

## Privacidade

Local e privado: sem rede externa, sem CDN, sem telemetria. Suas entradas nunca saem desta máquina.

## Limites honestos

Órbitas circulares, coplanares, queimas impulsivas. Sem mudança de plano nem perdas reais.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
