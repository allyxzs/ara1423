# ARA 1423 · Orbit Transfer Calculator

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="logo">

**Transferencias de Hohmann vs bielíptica, con precio en delta-v y horas.**

![print](assets/print.png)

## Qué hace

Pone precio a dos formas de cambiar de órbita circular: la elipse de Hohmann de dos encendidos y el desvío bielíptico de tres, con tiempos y veredicto. LEO→GEO cuesta 3,85 km/s y 5,3 h vía Hohmann; la bielíptica solo gana con razones de radio enormes — sube rb y r2 en el tablero lima y mira cómo el ahorro cambia de signo mientras el reloj explota.

![chart](assets/grafico.svg)

## Demo (salida real)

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

## Cómo ejecutarlo

Solo biblioteca estándar, cero dependencias. El servidor escucha solo en `127.0.0.1:14230`.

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

## Pruebas

Las pruebas cubren las matemáticas centrales, la API HTTP y los tres idiomas (diccionarios EN/PT/ES con las mismas claves, READMEs enlazados).

## Privacidad

Local y privado: sin red externa, sin CDN, sin telemetría. Tus entradas nunca salen de esta máquina.

## Límites honestos

Órbitas circulares, coplanares, encendidos impulsivos. Sin cambio de plano ni pérdidas reales.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
