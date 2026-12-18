# ARA 1423 · Orbit Transfer Calculator

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="logo">

**Hohmann vs bi-elliptic transfers, priced in delta-v and hours.**

![print](assets/print.png)

## What it does

Prices two ways to change circular orbits: the two-burn Hohmann ellipse and the three-burn bi-elliptic detour, with transfer times and a verdict. LEO→GEO costs 3.85 km/s and 5.3 h via Hohmann; the bi-elliptic only wins at very large radius ratios — push rb and r2 in the lime ellipse board and watch the saving flip sign while the clock explodes.

![chart](assets/grafico.svg)

## Demo (real output)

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

## Run it

Standard library only, zero dependencies. The server binds to `127.0.0.1:14230` only.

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

## Tests

Tests cover the core math, the HTTP API and the three languages (EN/PT/ES dictionaries with identical keys, READMEs linked).

## Privacy

Local-first: no external network, no CDN, no telemetry. Your inputs never leave this machine.

## Honest limits

Circular, coplanar, impulsive burns only. No plane change, no finite-burn or perturbation losses.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
